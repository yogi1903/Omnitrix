"""Reviewed personal integrations. Never read the user's normal browser profile."""

import ipaddress
import os
import re
import socket
import ssl
from datetime import UTC, date, datetime, timedelta
from email.message import EmailMessage
from email.policy import SMTP
from http.client import HTTPSConnection
from io import BytesIO
from pathlib import Path
from urllib.parse import urljoin, urlsplit
from uuid import uuid4

import local_runtime as runtime
from workspace_files import Denied, regular

TOOLS = {
    "browse": (
        "Visit a public HTTPS page in an isolated browser. First line URL, optional subsequent steps: click CSS, fill CSS | value, select CSS | value, wait CSS, read CSS, links. Only same-origin GET requests.",
        "workflow",
    ),
    "feed": ("Read recent items from a public HTTPS RSS or Atom URL.", "url"),
    "agenda": ("Read local iCalendar files for the next 7 days.", "days"),
    "event": (
        "Create a personal .ics calendar file. Format: YYYY-MM-DD HH:MM | duration in minutes | title. Local time.",
        "event",
    ),
    "draft": (
        "Save an unsent local .eml email draft. Format: recipient@example.org | subject | body.",
        "message",
    ),
}
MAX_BYTES = 2 * 1024 * 1024


def public_url(value):
    try:
        parts = urlsplit(value)
        host = parts.hostname or ""
        if (
            parts.scheme != "https"
            or parts.port not in (None, 443)
            or parts.username is not None
            or not re.fullmatch(r"[a-zA-Z0-9.-]+", host)
            or "." not in host
            or not value.isascii()
            or "\\" in value
            or any(ord(c) <= 32 or ord(c) == 127 for c in value)
            or host.lower().endswith((".local", ".internal", ".localhost", "."))
            or len(value) > 2048
        ):
            raise ValueError()
    except ValueError as exc:
        raise Denied("Use a public HTTPS address on port 443 without credentials.") from exc
    return host


def fetch(url, host, limit=MAX_BYTES):
    """Validate every answer, connect to that IP, and verify TLS for the original name."""
    if public_url(url) != host:
        raise Denied("Cross-site request blocked.")
    records = socket.getaddrinfo(host, 443, type=socket.SOCK_STREAM)
    ips = [ipaddress.ip_address(row[4][0]) for row in records]
    if not ips or any(not ip.is_global or ip.is_multicast or ip.is_reserved for ip in ips):
        raise Denied("Only public internet addresses are supported.")
    parsed = urlsplit(url)
    target = parsed.path or "/"
    if parsed.query:
        target += "?" + parsed.query
    context = ssl.create_default_context()
    conn = HTTPSConnection(host, 443, timeout=7, context=context)
    try:
        address = next((ip for ip in ips if ip.version == 4), ips[0])
        with socket.create_connection((str(address), 443), timeout=6) as raw:
            conn.sock = context.wrap_socket(raw, server_hostname=host)
            conn.request(
                "GET", target, headers={"User-Agent": "Omnitrix/1.0", "Accept-Encoding": "identity"}
            )
            reply = conn.getresponse()
            if reply.status in (301, 302, 303, 307, 308):
                raise Denied("Redirect blocked. Approve the destination URL directly.")
            if reply.status != 200 or reply.getheader("Content-Encoding", "identity") != "identity":
                raise Denied(f"Source unavailable (HTTP {reply.status}).")
            body = reply.read(limit + 1)
            if len(body) > limit:
                raise Denied("Source exceeds the request size limit.")
            return reply.getheader("Content-Type", "text/plain"), body
    finally:
        conn.close()


def workflow(value):
    lines = [line.strip() for line in value.splitlines() if line.strip()]
    if not lines or len(lines) > 9:
        raise Denied("Supply one URL and up to eight browser actions.")
    url = lines.pop(0)
    public_url(url)
    steps = []
    for line in lines:
        op, _, rest = line.partition(" ")
        selector, sep, arg = rest.partition(" | ")
        if (
            op not in ("click", "fill", "select", "wait", "read", "links")
            or (op != "links" and not selector)
            or (op in ("fill", "select")) != bool(sep)
            or (op == "links" and rest)
            or len(selector) > 240
        ):
            raise Denied(
                "Use click CSS, wait CSS, read CSS, links, select CSS | value or fill CSS | value."
            )
        steps.append((op, selector, arg))
    return url, steps


def prepare(name, value):
    if name == "browse":
        workflow(value)
    if name == "feed":
        public_url(value)
    if name == "agenda" and (not value.isdecimal() or len(value) > 2 or not 1 <= int(value) <= 31):
        raise Denied("Use /agenda or /agenda followed by 1–31 days.")
    detail = TOOLS[name][0] + "\n\n" + value
    if name == "browse":
        detail += "\n\nThis site can see your IP, page requests and form input. Do not enter secrets or approve sensitive actions."
    if name in ("agenda", "event", "draft"):
        detail += "\n\n" + str(runtime.DATA / ("Drafts" if name == "draft" else "Calendars"))
    return detail, {"name": name, "value": value, "data": str(runtime.DATA)}


def browse(value):
    from playwright.sync_api import Error, sync_playwright

    os.environ["PLAYWRIGHT_BROWSERS_PATH"] = str(runtime.BIN / "assistant-browser")
    url, steps = workflow(value)
    host = public_url(url)
    remaining = 6 * 1024 * 1024
    count = 0
    errors = []

    def serve(route):
        nonlocal remaining, count
        request = route.request
        count += 1
        if (
            count > 36
            or remaining <= 0
            or request.method != "GET"
            or request.resource_type not in ("document", "stylesheet", "script", "fetch", "xhr")
        ):
            route.abort()
            return
        try:
            content, body = fetch(request.url, host, min(remaining, MAX_BYTES))
            remaining -= len(body)
        except (Denied, OSError, ValueError) as exc:
            if request.resource_type == "document":
                errors.append(
                    str(exc) if isinstance(exc, Denied) else "Could not load the selected site."
                )
            route.abort()
            return
        route.fulfill(
            status=200,
            body=body,
            content_type=content,
            headers={
                "Content-Security-Policy": "default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; object-src 'none'; frame-src 'none'; form-action 'self'; base-uri 'none'",
                "Referrer-Policy": "no-referrer",
            },
        )

    try:
        with sync_playwright() as driver:
            browser = driver.chromium.launch(
                headless=True,
                chromium_sandbox=True,
                args=[
                    "--host-resolver-rules=MAP * ~NOTFOUND",
                    "--disable-background-networking",
                    "--force-webrtc-ip-handling-policy=disable_non_proxied_udp",
                ],
            )
            try:
                ctx = browser.new_context(
                    accept_downloads=False, service_workers="block", permissions=[]
                )
                ctx.route("**/*", serve)
                ctx.route_web_socket("**/*", lambda route: route.close())
                page = ctx.new_page()
                page.set_default_timeout(4500)
                page.goto(url, wait_until="domcontentloaded", timeout=13000)
                result = []
                for op, selector, arg in steps:
                    if op == "links":
                        for link in page.locator("a[href]").all()[:25]:
                            href = urljoin(page.url, link.get_attribute("href") or "")
                            if href.startswith("https://"):
                                result.append(f"{link.inner_text()[:100]} · {href[:300]}")
                        continue
                    item = page.locator(selector)
                    if op == "read":
                        result.append(item.inner_text()[:12000])
                    elif op == "click":
                        item.click()
                    elif op == "fill":
                        item.fill(arg)
                    elif op == "select":
                        item.select_option(arg)
                    elif op == "wait":
                        item.wait_for(state="visible")
                if errors:
                    raise Denied(errors[0])
                if not result:
                    result.append(page.locator("body").inner_text()[:16000])
                return f"{page.title()}\n{page.url}\n\n" + "\n".join(result)
            finally:
                browser.close()
    except Error as exc:
        raise Denied(
            errors[0]
            if errors
            else "Browser action failed. Check the page, selectors and local Playwright installation."
        ) from exc


def feed(value):
    import feedparser

    _, body = fetch(value, public_url(value))
    parsed = feedparser.parse(BytesIO(body), resolve_relative_uris=False)
    if not parsed.entries:
        raise Denied("No RSS or Atom items found.")
    return "\n\n".join(
        f"{item.get('title', 'Untitled')[:300]}\n{item.get('published', '')} {item.get('link', '')[:500]}"
        for item in parsed.entries[:15]
    )


def save(folder, data, suffix):
    folder.mkdir(exist_ok=True, parents=True)
    regular(folder, directory=True)
    dest = folder / (uuid4().hex + suffix)
    with dest.open("xb") as f:
        f.write(data)
    return dest


def draft(folder, value):
    fields = [s.strip() for s in value.split("|", 2)]
    if (
        len(fields) != 3
        or not all(fields)
        or not re.fullmatch(r"[^@\s<>,;]+@[\w.-]+\.\w+", fields[0])
        or any(ch in fields[1] for ch in "\r\n")
    ):
        raise Denied("Use /draft address@example.org | Subject | Message.")
    msg = EmailMessage(policy=SMTP)
    msg["To"], msg["Subject"] = fields[:2]
    msg["X-Unsent"] = "1"
    msg.set_content(fields[2])
    return "Unsent draft saved locally\n" + str(save(folder, msg.as_bytes(), ".eml"))


def calendar(folder, name, value):
    import icalendar
    import recurring_ical_events

    if name == "event":
        try:
            stamp, duration, title = [x.strip() for x in value.split("|", 2)]
            start = datetime.strptime(stamp, "%Y-%m-%d %H:%M").astimezone()
            if not title or not 1 <= int(duration) <= 1440:
                raise ValueError()
        except (ValueError, OSError) as exc:
            raise Denied("Use /event YYYY-MM-DD HH:MM | minutes | title.") from exc
        cal = icalendar.Calendar()
        cal.add("version", "2.0")
        cal.add("prodid", "-//Omnitrix//Personal calendar//EN")
        event = icalendar.Event()
        event.add("uid", uuid4().hex + "@omnitrix.local")
        event.add("summary", title)

        event.add("dtstamp", datetime.now(UTC))
        event.add("dtstart", start.astimezone(UTC))
        event.add("dtend", start.astimezone(UTC) + timedelta(minutes=int(duration)))
        cal.add_component(event)
        return "Saved local calendar event\n" + str(save(folder, cal.to_ical(), ".ics"))
    today = date.today()
    end = today + timedelta(days=int(value))
    rows = []
    if folder.exists():
        regular(folder, directory=True)
        for index, path in enumerate(folder.glob("*.ics")):
            if index >= 100 or regular(path).st_size > MAX_BYTES:
                raise Denied("Use at most 100 calendar files of up to 2 MiB each.")
            cal = icalendar.Calendar.from_ical(path.read_bytes())
            for event in recurring_ical_events.of(cal).between(
                today - timedelta(days=1), end + timedelta(days=1)
            ):
                dt = event.decoded("DTSTART")
                if isinstance(dt, datetime):
                    dt = dt.astimezone()
                    day = dt.date()
                    stamp = dt.strftime("%Y-%m-%d %H:%M")
                else:
                    day = dt
                    stamp = str(dt) + " · All day"
                if today <= day < end:
                    rows.append(f"{stamp}  {str(event.get('SUMMARY', 'Untitled'))[:200]}")
    return "\n".join(sorted(rows)[:100]) or "No upcoming events. Add .ics files to " + str(folder)


def run(spec):
    name, value = spec["name"], spec["value"]
    if name == "browse":
        return browse(value)
    if name == "feed":
        return feed(value)
    folder = Path(spec["data"])
    if name == "draft":
        return draft(folder / "Drafts", value)
    return calendar(folder / "Calendars", name, value)

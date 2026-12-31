import math
import random
import sys
import time
from collections import defaultdict
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

STEP = 30
MINUTE = 60
HOUR = 3600
DAY = 24 * HOUR
GB = 1024**3

SECONDS = [0.001, 0.0025, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1, 2.5, 5, 10, 20, 30, 60]
ROUTES = [
    ("GET", "/projects/{id}/changes", 3, 0.006, "200"),
    ("GET", "/projects", 0.8, 0.003, "200"),
    ("GET", "/sidebar", 0.5, 0.002, "200"),
    ("GET", "/subscriptions", 0.3, 0.003, "200"),
    ("GET", "/inbox", 0.6, 0.004, "200"),
    ("GET", "/live", 0.4, 0.003, "200"),
    ("GET", "/auth/me", 0.4, 0.002, "200"),
    ("GET", "web", 1.5, 0.002, "200"),
    ("POST", "/events", 0.07, 0.009, "201"),
    ("PATCH", "/events/{id}", 0.05, 0.01, "204"),
    ("PATCH", "/events/{id}/occurrences/{date}", 0.02, 0.011, "204"),
    ("DELETE", "/events/{id}", 0.02, 0.008, "204"),
    ("PUT", "/events/{id}/answer", 0.04, 0.007, "204"),
]
TASKS = {
    "reminders": (MINUTE, 0.012),
    "google_sync": (MINUTE, 1.1),
    "ics_refresh": (HOUR, 2.8),
    "cleanup": (HOUR, 0.02),
}
SUBSCRIPTIONS = {"google": 9, "ics": 14}


class Demo:
    def __init__(self, start: float, now: float) -> None:
        self.random = random.Random(4800)
        self.values: dict[str, float] = defaultdict(float)
        self.outage = (now - 9 * HOUR, now - 7.5 * HOUR)
        self.update_at = now - 14 * HOUR
        self.login_expired_at = now - 4 * HOUR
        self.version = "1.4.0"
        self.process_start = start - 5 * DAY
        self.online = {"web": 1, "app": 3}
        self.events = {"hytte": 2140, "google": 3870, "ics": 1265}
        self.unsent = 0

    def key(self, name: str, labels: dict[str, str]) -> str:
        inner = ",".join(f'{label}="{value}"' for label, value in labels.items())
        return f"{name}{{{inner}}}" if inner else name

    def count(self, name: str, amount: float = 1, **labels: str) -> None:
        self.values[self.key(name, labels)] += amount

    def gauge(self, name: str, value: float, **labels: str) -> None:
        self.values[self.key(name, labels)] = value

    def observe(self, name: str, value: float, **labels: str) -> None:
        for bound in SECONDS:
            self.count(f"{name}_bucket", value <= bound, **labels, le=str(bound))
        self.count(f"{name}_bucket", **labels, le="+Inf")
        self.count(f"{name}_sum", value, **labels)
        self.count(f"{name}_count", **labels)

    def times(self, mean: float) -> int:
        whole, part = divmod(mean, 1)
        return int(whole) + (self.random.random() < part)

    def around(self, median: float, spread: float = 0.6) -> float:
        return median * self.random.lognormvariate(0, spread)

    def step(self, at: float) -> None:
        if self.update_at <= at < self.update_at + STEP:
            self.values.clear()
            self.version = "1.5.0"
            self.process_start = at
        hour = (at - time.timezone) % DAY / HOUR
        activity = 0.06 + 0.94 * math.exp(-(((hour - 15) % 24 - 24 * ((hour - 15) % 24 > 12)) ** 2) / 30)
        outage = self.outage[0] <= at < self.outage[1]
        self.serve(activity)
        self.work(at, outage)
        self.remind(activity)
        self.store(at, activity, outage)

    def serve(self, activity: float) -> None:
        for client, people in (("web", 5), ("app", 9)):
            if self.random.random() < 0.08:
                self.online[client] = self.times(self.around(people * activity, 0.2))
            self.gauge("hytte_live_connections", self.online[client], client=client)
        for method, route, weight, median, status in ROUTES:
            for _ in range(self.times(weight * activity * 3)):
                roll = self.random.random()
                if roll < 0.0002:
                    self.request(method, route, self.around(median), "500")
                    self.log("error", "hytte_server::error")
                elif roll < 0.01:
                    self.request(method, route, self.around(0.001), "401")
                else:
                    self.request(method, route, self.around(median), status)
                    if route.startswith("/events"):
                        self.observe("hytte_database_write_wait_seconds", self.around(0.0004, 1.2))
                    if method == "POST":
                        self.events["hytte"] += 1
        self.request("GET", "/healthz", self.around(0.0003), "204")
        if self.random.random() < 0.03 * activity:
            status = self.random.choices(("200", "401", "429"), (60, 33, 7))[0]
            self.request("POST", "/auth/login", self.around(0.2, 0.2), status)
        self.count("process_cpu_seconds_total", STEP * self.around(0.004 + 0.03 * activity, 0.3))
        self.gauge("process_resident_memory_bytes", (62 + 30 * activity) * 1e6 * self.around(1, 0.02))
        self.gauge("process_open_fds", 31 + sum(self.online.values()))

    def request(self, method: str, route: str, seconds: float, status: str) -> None:
        self.count("hytte_http_requests_total", route=route, method=method, status=status)
        self.observe("hytte_http_request_duration_seconds", seconds, route=route, method=method)

    def log(self, level: str, module: str) -> None:
        self.count("hytte_log_messages_total", level=level, module=module)

    def ask(self, service: str, median: float, error_rate: float) -> None:
        failed = self.random.random() < error_rate
        self.observe(
            "hytte_outgoing_request_duration_seconds",
            20 if failed and error_rate > 0.5 else self.around(median),
            service=service,
            outcome="error" if failed else "ok",
        )

    def work(self, at: float, outage: bool) -> None:
        for task, (every, median) in TASKS.items():
            if at % every < STEP or at == self.process_start:
                self.observe("hytte_task_duration_seconds", self.around(median, 0.3), task=task, outcome="ok")
                self.gauge("hytte_task_last_success_timestamp_seconds", at, task=task)
                if task == "google_sync":
                    for _ in range(SUBSCRIPTIONS["google"]):
                        self.ask("google", 0.18, 0.95 if outage else 0.001)
                        if outage:
                            self.log("warn", "hytte_server::subscriptions::google::sync")
                if task == "ics_refresh":
                    for _ in range(SUBSCRIPTIONS["ics"]):
                        self.ask("ics", 0.5, 0.03)
                    self.log("warn", "hytte_server::subscriptions::ics")
        if at % DAY == HOUR:
            self.observe("hytte_task_duration_seconds", self.around(0.9, 0.2), task="backup", outcome="ok")
            self.gauge("hytte_task_last_success_timestamp_seconds", at, task="backup")
        self.gauge("hytte_last_backup_timestamp_seconds", (at - HOUR) // DAY * DAY + HOUR)

    def remind(self, activity: float) -> None:
        for _ in range(self.times(0.25 * activity)):
            self.ask("push", 0.14, 0.02)
        if self.random.random() < 0.004 * activity:
            self.ask("email", 0.8, 0.05)

    def store(self, at: float, activity: float, outage: bool) -> None:
        if self.random.random() < 0.05 * activity:
            self.events["google"] += 1
        if outage:
            self.unsent += self.random.random() < 0.06
        else:
            self.unsent = 0
        self.gauge("hytte_unsent_changes", self.unsent)
        for source, events in self.events.items():
            self.gauge("hytte_events", events, source=source)
        google_failed = 8 if outage else 0
        google_expired = 1 if at >= self.login_expired_at else 0
        ics_failed = 1
        for source, state, calendars in (
            ("google", "failed", google_failed),
            ("google", "login_expired", google_expired),
            ("google", "synced", SUBSCRIPTIONS["google"] - google_failed - google_expired),
            ("ics", "failed", ics_failed),
            ("ics", "synced", SUBSCRIPTIONS["ics"] - ics_failed),
        ):
            self.gauge("hytte_subscriptions", calendars, source=source, state=state)
        self.gauge("hytte_unreadable_events", 3)
        self.gauge("hytte_users", 12)
        self.gauge("hytte_active_users", 9, period="week")
        self.gauge("hytte_active_users", 11, period="month")
        self.gauge("hytte_projects", 7)
        self.gauge("hytte_push_devices", 13)
        size = sum(self.events.values()) * 2600
        self.gauge("hytte_database_bytes", size, part="data")
        self.gauge("hytte_database_bytes", 4.1e6, part="wal")
        self.gauge("hytte_disk_size_bytes", 78 * GB)
        self.gauge("hytte_disk_free_bytes", 41 * GB - 2 * size)
        self.gauge("process_start_time_seconds", self.process_start)
        self.gauge("hytte_build_info", 1, version=self.version)

    def render(self) -> str:
        return "".join(f"{key} {value}\n" for key, value in self.values.items())


def main() -> None:
    now = time.time() // STEP * STEP
    at = now - DAY
    demo = Demo(at, now)
    with Path(sys.argv[1]).open("w") as history:
        while at < now:
            demo.step(at)
            for key, value in demo.values.items():
                name, _, labels = key.partition("{")
                labels = f",{labels}" if labels else "}"
                history.write(f'{name}{{instance="demo",job="hytte"{labels} {value} {at:.0f}\n')
            history.write(f'up{{instance="demo",job="hytte"}} 1 {at:.0f}\n')
            at += STEP
        history.write("# EOF\n")

    class Handler(BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            nonlocal at
            while at < time.time():
                demo.step(at)
                at += STEP
            body = demo.render().encode()
            self.send_response(200)
            self.send_header("Content-Type", "text/plain; version=0.0.4")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, format: str, *args: object) -> None:
            return

    HTTPServer(("127.0.0.1", 4802), Handler).serve_forever()


if __name__ == "__main__":
    main()

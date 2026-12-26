#!/usr/bin/env python3
"""Asks for more than it takes, over many connections: `hold.py HOW COUNT HOST[:PORT] [RATE [FROM]]`.

HOW is what is asked for on each connection and what is taken of it:
  home   the front page two hundred times over, and nothing is taken
  big    one large file, and nothing is taken
  sip    the same, and RATE bytes of it are taken a second
  many   the same over http/2, a hundred times on each connection, whose windows stay as small as they come
With a port it is asked over plain http there, else over TLS. FROM is the address of this machine they come from. It says `held` once all of it is asked for, and then a line for each
second: how many connections are still open, and how many bytes came in all.
"""

import resource
import socket
import ssl
import struct
import sys
import time

how, count, where = sys.argv[1], int(sys.argv[2]), sys.argv[3]
rate = int(sys.argv[4]) if len(sys.argv) > 4 else 0
source = (sys.argv[5], 0) if len(sys.argv) > 5 else None
host, _, port = where.partition(":")
# How many files one of these connections asks for over http/2: fewer than any server refuses.
STREAMS = 100
resource.setrlimit(resource.RLIMIT_NOFILE, (count + 100, count + 100))
trust = ssl.create_default_context()
trust.check_hostname, trust.verify_mode = False, ssl.CERT_NONE
trust.set_alpn_protocols(["h2" if how == "many" else "http/1.1"])


def words(path):
    return f"GET {path} HTTP/1.1\r\nHost: {host}\r\nAccept-Encoding: identity\r\n\r\n".encode()


def frame(kind, flags, stream, body):
    return struct.pack(">I", len(body))[1:] + bytes([kind, flags]) + struct.pack(">I", stream) + body


def streams(path):
    """The same request on many streams of one http/2 connection."""

    def text(value):
        return bytes([len(value)]) + value.encode()

    # From the fixed table: GET, https and the names of :path and :authority; nothing is remembered.
    head = b"\x82\x87\x04" + text(path) + b"\x01" + text(host)
    asked = [frame(1, 5, 2 * stream + 1, head) for stream in range(STREAMS)]
    return b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n" + frame(4, 0, 0, b"") + b"".join(asked)


ASKED = {"home": words("/") * 200, "big": words("/big.txt"), "sip": words("/big.txt"), "many": streams("/big.txt")}


def connect():
    line = socket.socket()
    # What waits here unread is little, as it is on whoever does this on purpose.
    line.setsockopt(socket.SOL_SOCKET, socket.SO_RCVBUF, 4096)
    line.settimeout(20)
    if source:
        line.bind(source)
    line.connect((host, int(port or 443)))
    line = line if port else trust.wrap_socket(line, server_hostname=host)
    line.sendall(ASKED[how])
    line.setblocking(False)
    return line


lines, came, refused = set(), 0, 0
for _ in range(count):
    try:
        lines.add(connect())
    except OSError:
        refused += 1
print(f"held {len(lines)}, refused {refused}", flush=True)
while lines:
    time.sleep(1)
    for line in list(lines) if rate else []:
        try:
            some = line.recv(rate)
            came += len(some)
            if not some:
                lines.discard(line)
        except (BlockingIOError, ssl.SSLWantReadError):
            pass
        except OSError:
            lines.discard(line)
    print(f"open {len(lines)}, {came} bytes", flush=True)
print("all let go", flush=True)

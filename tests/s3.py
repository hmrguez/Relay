"""Exercise the actual AWS CLI without accessing a remote account."""
from http.server import BaseHTTPRequestHandler, HTTPServer
import os
import subprocess
import threading


class Mock(BaseHTTPRequestHandler):
    def send_body(self, body=b""):
        self.send_response(200)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_PUT(self):
        if self.headers.get("Expect") == "100-continue":
            self.send_response_only(100)
            self.end_headers()
        self.server.data = self.rfile.read(int(self.headers["content-length"]))
        self.send_body()

    def do_GET(self):
        if "list-type" in self.path:
            self.send_body(
                b'<ListBucketResult xmlns="http://s3.amazonaws.com/doc/2006-03-01/">'
                b"<IsTruncated>false</IsTruncated><Contents><Key>demo.txt</Key>"
                b"<Size>5</Size></Contents></ListBucketResult>"
            )
        else:
            self.send_body(self.server.data)


with HTTPServer(("127.0.0.1", 0), Mock) as server:
    threading.Thread(target=server.serve_forever, daemon=True).start()
    env = dict(
        os.environ,
        AWS_ACCESS_KEY_ID="test",
        AWS_SECRET_ACCESS_KEY="test",
        AWS_CONFIG_FILE="/dev/null",
        AWS_SHARED_CREDENTIALS_FILE="/dev/null",
        AWS_EC2_METADATA_DISABLED="true",
        RELAY_S3_TEST_PORT=str(server.server_port),
    )
    command = ["cargo", "test", "--locked", "s3_live", "--", "--ignored"]
    raise SystemExit(subprocess.run(command, env=env).returncode)

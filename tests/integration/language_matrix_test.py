import importlib.util
import pathlib
import unittest


spec = importlib.util.spec_from_file_location(
    "language_matrix", pathlib.Path(__file__).resolve().parents[2] / "scripts/poc/run-language-matrix.py"
)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class ServerRequestTest(unittest.TestCase):
    def test_reply_matches_lsp_request_kind_and_configuration_count(self):
        process = module.LspProcess.__new__(module.LspProcess)
        process._php_target = "8.4"
        process.root = pathlib.Path("/tmp/arp-fixture")
        replies = []
        process._write = replies.append
        process._handle_server_request({"id": 1, "method": "workspace/configuration", "params": {"items": [{}, {}]}})
        process._handle_server_request({"id": 2, "method": "window/showMessageRequest"})
        process._handle_server_request({"id": 3, "method": "unknown/method"})
        self.assertEqual(replies[0]["result"], [{"php.version": "8.4"}, {"php.version": "8.4"}])
        self.assertIsNone(replies[1]["result"])
        self.assertEqual(replies[2]["error"]["code"], -32601)


if __name__ == "__main__":
    unittest.main()

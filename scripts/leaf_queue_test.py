"""Run with uv run --script scripts/leaf_queue_test.py."""
# /// script
# dependencies = ["capstone==5.0.6", "pefile==2024.8.26", "networkx==3.4.2"]
# ///
import unittest

import leaf_queue as queue


class QueueTest(unittest.TestCase):
    def audit(self, code, edges=()):
        raw = bytes.fromhex(code)
        end = len(raw) - 1
        fn = dict(entry=0, ranges=[[0, end]],
                  blocks=[dict(start=0, end=end, edges=edges)])
        decoder = queue.cs.Cs(queue.cs.CS_ARCH_X86, queue.cs.CS_MODE_32)
        decoder.detail = True
        return queue.audit(fn, 0, raw, decoder)[:2]

    def test_false_leaf(self):
        # A clipped body ending in a regular instruction, as at 0043ad20.
        self.assertIn("open-end", self.audit("8b 40 04")[1])
        self.assertIn("decode", self.audit("e8 ff")[1])
        self.assertIn("indirect", self.audit("ff 51 04 c3")[1])
        self.assertEqual(self.audit("8b 40 04 c3"), (set(), set()))

    def test_tail_and_recursive_edges(self):
        edge = dict(kind="jump", site=0, computed=False, target=6)
        self.assertEqual(self.audit("eb 04", [edge]), ({6}, set()))
        self.assertEqual(self.audit("e8 fb ff ff ff c3"), ({0}, {"flow-disagreement"}))
        self.assertIn("mid-instruction", self.audit("75 ff c3")[1])

    def test_cycles_and_disjoint_workers(self):
        graph = queue.nx.DiGraph()
        graph.add_edges_from([(4, 3), (3, 2), (2, 3), (2, 1)])
        self.assertEqual(queue.layers(graph), {1:(0,1), 2:(1,2), 3:(1,2), 4:(2,4)})
        rows = [dict(entry=i, status=s, size=i) for i,s in enumerate(
            ["review", "dependent", "leaf", "leaf", "leaf"], start=1)]
        queue.distribute(rows, 2)
        self.assertEqual([r.get("worker") for r in rows], [None, None, 2, 2, 1])


if __name__ == "__main__":
    unittest.main()

import struct
import unittest

from network_replay import verify_pause_buffer


class PausedMessages(unittest.TestCase):
    def setUp(self):
        movement = struct.pack("<BBBhh", 13, 1, 5, 120, 150)
        time = struct.pack("<BH", 18, 55)
        self.rows = []
        queue = bytearray()

        def sample(phase, data=b""):
            self.rows.append(dict(event="pauseBuffer", phase=phase, data=list(data),
                                  contents=list(queue), position=len(queue), remoteInput=2, seconds=60))

        sample("before-beginBuffer")
        sample("after-beginBuffer")
        for data in (movement, time):
            queue.extend(struct.pack("<II", 2, len(data)) + data)
            sample("receive", data)
        sample("receive", bytes([10, 1, 0]))
        sample("before-finishBuffer")
        queue.clear()
        sample("after-finishBuffer")

    def test_discards_messages_at_the_end_of_the_stream(self):
        verify_pause_buffer(self.rows)

    def test_requires_both_buffered_commands_and_immediate_resume(self):
        for index in range(len(self.rows)):
            with self.subTest(index=index), self.assertRaises(ValueError):
                verify_pause_buffer(self.rows[:index] + self.rows[index + 1:])

    def test_rejects_rewind_replay_and_early_reset(self):
        for index, change in ((-2, dict(position=0)), (-1, dict(remoteInput=3)),
                              (-1, dict(seconds=55)), (-3, dict(position=0, contents=[]))):
            with self.subTest(change=change), self.assertRaises(ValueError):
                rows = self.rows.copy()
                rows[index] = rows[index] | change
                verify_pause_buffer(rows)

    def test_rejects_wrong_sender_and_queued_resume(self):
        self.rows[2]["contents"][0] = 4
        with self.assertRaises(ValueError):
            verify_pause_buffer(self.rows)
        self.rows[2]["contents"][0] = 2
        resume = self.rows[4]
        resume["contents"].extend(struct.pack("<II", 2, 3) + bytes(resume["data"]))
        resume["position"] = len(resume["contents"])
        with self.assertRaises(ValueError):
            verify_pause_buffer(self.rows)

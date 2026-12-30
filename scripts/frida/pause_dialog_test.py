import unittest

from pause_dialog import check_pause


class PauseTargets(unittest.TestCase):
    def setUp(self):
        self.trace = [
            ["active", 1], ["BeginMessageBuffering"], ["CGaming.CollectPauseTimers"],
            ["CGame.CollectPauseTimers"], ["QueueActiveTimers"], ["Append", 2, 0],
            ["targets", [["Playback", 0], ["Slot", "arena", 2],
                         ["Clock", "video"], ["Slot", "player", 2]]],
            ["Stop", 0, 0], ["SuspendSlot", "arena", 2], ["SuspendClock", "video"],
            ["SuspendSlot", "player", 2], ["RefreshInputChainCursor"], ["Play", 1, "pause"],
            ["DoModal", 247, 255, 553, 345], ["result", 0x80CA], ["Stop", 1, "pause"],
            ["RefreshInputChainCursor"], ["ResumePlayback", 0], ["ResumeSlot", "arena", 2],
            ["ResumeClock", "video"], ["ResumeSlot", "player", 2],
            ["SyncKeyLatchAfterModal", 1], ["EndMessageBuffering"], ["Resize"],
        ]

    def test_completed_sound_can_leave_the_registered_list(self):
        before = check_pause(self.trace)
        self.trace[0][1] = 0
        self.trace[6][1].pop(0)
        after = [call for call in self.trace if call[0] not in ("Append", "ResumePlayback")
                 and call[:2] != ["Stop", 0]]
        self.assertEqual(check_pause(after), before)

    def test_same_timer_number_does_not_identify_its_owner(self):
        self.trace[18][1] = "player"
        with self.assertRaises(AssertionError):
            check_pause(self.trace)

    def test_rejects_missing_calls_in_both_loops(self):
        both_missing = [row for row in self.trace if row[0] not in ("SuspendClock", "ResumeClock")]
        with self.assertRaises(AssertionError):
            check_pause(both_missing)

    def test_pause_player_must_stop_before_restoring_targets(self):
        self.trace[15][2] = "level"
        with self.assertRaises(AssertionError):
            check_pause(self.trace)

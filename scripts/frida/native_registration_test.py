import unittest

from native_registration import validate_casts


class InheritedCasts(unittest.TestCase):
    chain = [(1, None, [17]), (2, 1, []), (3, 2, [18])]

    def test_direct_and_inherited_interfaces(self):
        validate_casts(self.chain, {1: {17: 4}, 2: {17: 4}, 3: {17: 4, 18: 8}})

    def test_unlinked_id_at_the_inherited_offset(self):
        reason = r"class 3 TryCast missing IDs \[17\], unexpected IDs \[11\]"
        with self.assertRaisesRegex(ValueError, reason):
            validate_casts(self.chain, {3: {11: 4, 18: 8}})

    def test_explicit_link_controls_availability(self):
        validate_casts([(1, None, [11]), (2, 1, [])], {1: {11: 4}, 2: {11: 4}})

    def test_base_cycle(self):
        with self.assertRaisesRegex(ValueError, "base class cycle at 2 for class 3"):
            validate_casts([(1, 2, []), (2, 1, []), (3, 2, [])], {3: {}})


if __name__ == "__main__":
    unittest.main()

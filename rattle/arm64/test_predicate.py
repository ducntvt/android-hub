import unittest

from predicate import Predicate


def lower(expr):
    return Predicate(
        "#![dialect(Rattle)]\npub fn sample(n: u16) -> bool { " + expr + " }"
    ).lower()


class PredicateTests(unittest.TestCase):
    def test_unsigned_comparisons_and_mask(self):
        ir = lower("(n & 32768) != 0 && n < 65535")
        self.assertIn("and i16 %arg, 32768", ir)
        self.assertIn("icmp ne i16 %v0, 0", ir)
        self.assertIn("icmp ult i16 %arg, 65535", ir)
        self.assertIn("ret i1 %v3", ir)

    def test_boolean_precedence(self):
        ir = lower("n == 1 || n > 4 && n <= 7")
        self.assertIn("and i1 %v1, %v2", ir)
        self.assertIn("or i1 %v0, %v3", ir)

    def test_reject_unsupported_expressions(self):
        for expr in ["", "n", "n == 65536", "n == other", "n == 1; n == 2",
                     "n > 1 &&", "n < 4 < 5", "n / 0 == 1", "check(n)", "(n & 1 == 0"]:
            with self.subTest(expr=expr), self.assertRaises(ValueError):
                lower(expr)

    def test_reject_contracts_and_other_types(self):
        for header in ["pub fn f(n: u16) -> bool ensures { true }",
                       "pub fn f(n: i16) -> bool", "pub fn f(n: u16) -> u16"]:
            with self.subTest(header=header), self.assertRaises(ValueError):
                Predicate("#![dialect(Rattle)]\n" + header + " { n == 0 }")


if __name__ == "__main__":
    unittest.main()

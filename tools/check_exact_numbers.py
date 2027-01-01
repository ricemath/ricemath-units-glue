# Exact numbers use integer fractions; cited marks measurements, exact-ok marks limits or tables.
"""Check decimal Rust literals using exact integer arithmetic, without compiling Rust."""


def self_test() -> None:
    """Reject a rounded decimal before accepting the checker implementation."""
    assert check_text("0.3333333333333333", "case.rs") == [
        "case.rs:1: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]


if __name__ == "__main__":
    self_test()

# pyrmunitsglue

Python interface to the `ricemath-units-glue` Rust crate. The package calls the
crate's C library through the standard-library `ctypes` module; the platform
wheel carries that library in `pyrmunitsglue/_lib/`. It has no runtime
dependency.

```sh
pip install pyrmunitsglue
```

```python
import pyrmunitsglue
```

The interface is described in `docs/python.md` of the source repository:
https://github.com/ricemath/ricemath-units-glue-rust

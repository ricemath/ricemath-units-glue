step "Basics: the small rules of the repository (standard-library check)"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py
step "C library: parts list and pkg-config file of the archive"
basics_work=$(mktemp -d "${TMPDIR:-/tmp}/basics.XXXXXX")
python3 -I tools/make_sbom.py ricemath-units-glue-capi "$basics_work/capi.cdx.json"
test -s "$basics_work/capi.cdx.json"
mkdir -p "$basics_work/pkg/include" "$basics_work/pkg/lib"
cp capi/include/*.h "$basics_work/pkg/include/"
cp target/release/libricemath_units_glue_capi.so "$basics_work/pkg/lib/"
python3 -I tools/c_pkg_config.py "$basics_work/pkg" ricemath_units_glue_capi
PKG_CONFIG_PATH="$basics_work/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_units_glue_capi
# shellcheck disable=SC2046
cc -std=c99 capi/examples/example.c $(PKG_CONFIG_PATH="$basics_work/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_units_glue_capi) -Wl,-rpath,"$basics_work/pkg/lib" -o "$basics_work/example"
"$basics_work/example" | diff -u target/capi/example-expected.txt -

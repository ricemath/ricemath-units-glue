#ifndef TYPE_unary
#define TYPE_pairmap "QQQ$"
#define TYPE_exact "QQQQ$"
#define TYPE_unary "QQ$"
#define TYPE_scalar "QBQQ$"
#define TYPE_format "QQB$"
#define TYPE_triple "QQQQ$"
#define TYPE_four "QQQQQ$"
#define TYPE_measured "QBBQQ$"
#endif
/* C operation, Excel id, shape; argument help states units at registration. */
UDF(product, PRODUCT, pair, "Multiply two linear units.")
UDF(quotient, QUOTIENT, pair, "Divide two linear units.")
UDF(power, POWER, integer, "Raise a linear unit to an integer power.")
UDF(root, ROOT, integer, "Take an exact integer root of a linear unit.")
UDF(factor_value, FACTOR_VALUE, unary, "Unit factor in SI base units.")
UDF(conversion, CONVERSION, pairmap, "Exact ratio, pi power and zero between units.")
UDF(convert, CONVERT, scalar, "Scalar value from source units to target units.")
UDF(convert_exact, CONVERT_EXACT, exact, "Exact fraction from source units to target units.")
UDF(format_base, FORMAT_BASE, format, "Seven SI exponents and byte buffer capacity.")
UDF(symbol_of, SYMBOL_OF, unary, "Table symbol of a unit.")
UDF(find_unit, FIND_UNIT, unary, "Unit from a case sensitive symbol.")
UDF(find_prefix, FIND_PREFIX, unary, "Prefix symbol, name and decimal exponent.")
UDF(parse_unit, PARSE_UNIT, unary, "Unit from a unit expression.")
UDF(convert_text, CONVERT_TEXT, scalar, "Scalar value between unit expressions.")
UDF(arguments, ARGUMENTS, triple, "Signature rows with stated argument units.")
UDF(find_argument, FIND_ARGUMENT, four, "Signature argument with stated units.")
UDF(check_argument, CHECK_ARGUMENT, pairmap, "Conversion from supplied units to argument units.")
UDF(convert_text_u, CONVERT_TEXT_U, measured, "Value and std_dev between unit expressions.")

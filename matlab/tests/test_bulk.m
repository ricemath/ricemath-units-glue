function test_bulk()
    % Given a column with a bad row, when the bulk call runs, then the status marks it.
    % Copyright (c) 2026 Kevin J. Rice
    v = [1 2 NaN 4];
    [r, st] = ricemath_unitsglue_call_batch('convert', v, 1, 2);
    assert(st(3) == 1 && isnan(r{1}(3)));
    assert(all(st([1 2 4]) == 0));
    for i = [1 2 4]
        one = ricemath_unitsglue_call_batch('convert', v(i), 1, 2);
        assert(typecast(one{1}, 'uint64') == typecast(r{1}(i), 'uint64'));
    end
    % Given a constant input, then it equals the repeated column.
    [r2, st2] = ricemath_unitsglue_call_batch('convert', v, ones(1, 4), 2 * ones(1, 4));
    assert(isequaln(r2{1}, r{1}) && isequal(st2, st));
    % Given an empty column, then no row is made.
    [e, es] = ricemath_unitsglue_call_batch('convert', zeros(1, 0), 1, 2);
    assert(isempty(e{1}) && isempty(es));
    % Given columns of different length, then the call fails as the C call does (-4).
    failed = false;
    try
        ricemath_unitsglue_call_batch('convert', [1 2], [1 2 3], 2);
    catch
        failed = true;
    end
    assert(failed);
    % Given an unknown unit index, then the status is 4.
    [~, bad] = ricemath_unitsglue_call_batch('convert', 1, 1e9, 2);
    assert(bad == 4);
end

%!test test_bulk()

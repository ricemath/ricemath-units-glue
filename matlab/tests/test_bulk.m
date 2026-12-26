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

function test_bulk_statistics()
    % Given the reference rows, when statistics are asked for, then the named fields equal a second pass.
    % Copyright (c) 2026 Kevin J. Rice
    v = [1 4 NaN 2.5 9 NaN 7 3 8 0.5];
    [r, st, s] = ricemath_unitsglue_call_batch('convert', v, 0, 0, 'Summary', true, ...
                                               'Limits', [2 8], 'Histogram', [0 10 5]);
    good = r{1}(st == 0);
    t = s{1};
    assert(t.count == numel(good) && t.failed == numel(v) - numel(good));
    assert(abs(t.mean - mean(good)) < 1e-12 && abs(t.std_dev - std(good)) < 1e-12);
    assert(t.min_value == min(good) && t.max_value == max(good) && t.min_row == 9 && t.max_row == 4);
    assert(isequal(t.limits(:, 2)', [sum(good < 2) sum(good < 8)]));
    assert(isequal(t.limits(:, 3)', [sum(good >= 2) sum(good >= 8)]));
    assert(isequal(t.counts, arrayfun(@(b) sum(good >= 2 * b & good < 2 * b + 2), 0:4)));
    % Given no statistics argument, then the call works as before (no statistics).
    [plain, pst, none] = ricemath_unitsglue_call_batch('convert', v, 0, 0);
    assert(isempty(none) && isequaln(plain{1}, r{1}) && isequal(pst, st));
    % Given two parts, when merged, then the result equals the statistics of the joined input.
    [~, ~, a] = ricemath_unitsglue_call_batch('convert', v(1:4), 0, 0, 'Summary', true, 'Limits', 3);
    [~, ~, b] = ricemath_unitsglue_call_batch('convert', v(5:10), 0, 0, 'Summary', true, ...
                                              'Limits', 3, 'FirstRow', 4);
    [~, ~, w] = ricemath_unitsglue_call_batch('convert', v, 0, 0, 'Summary', true, 'Limits', 3);
    m = ricemath_unitsglue_merge_statistics(a{1}, b{1});
    for f = {'count', 'failed', 'min_row', 'min_value', 'max_row', 'max_value', 'limits'}
        assert(isequal(m.(f{1}), w{1}.(f{1})));
    end
    assert(abs(m.mean - w{1}.mean) < 1e-12 && abs(m.std_dev - w{1}.std_dev) < 1e-12);
    % Given an empty input or one element, then the result agrees with the Rust edge cases.
    [~, ~, e] = ricemath_unitsglue_call_batch('convert', zeros(1, 0), 0, 0, 'Summary', true);
    assert(e{1}.count == 0 && e{1}.failed == 0 && isnan(e{1}.mean) && isnan(e{1}.std_dev) && isnan(e{1}.min_value));
    [~, ~, o] = ricemath_unitsglue_call_batch('convert', 5, 0, 0, 'Summary', true);
    assert(o{1}.count == 1 && o{1}.mean == 5 && o{1}.min_row == 0 && isnan(o{1}.std_dev));
    [~, ~, f] = ricemath_unitsglue_call_batch('convert', NaN, 0, 0, 'Summary', true);
    assert(f{1}.count == 0 && f{1}.failed == 1);
end

%!test test_bulk_statistics()

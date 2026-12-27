function test_bulk_statistics()
    % Given the reference rows, when statistics are asked for,
    % then the named fields equal a second pass.
    % Copyright (c) 2026 Kevin J. Rice
    v = [1 4 NaN 2.5 9 NaN 7 3 8 0.5];
    [r, st, s] = ricemath_unitsglue_call_batch('convert', v, 0, 0, 'Summary', true, ...
                                               'Limits', [2 8], 'Histogram', [0 10 5]);
    good = r{1}(st == 0);
    t = s{1};
    assert(t.count == numel(good) && t.failed == numel(v) - numel(good));
    assert(abs(t.mean - mean(good)) < 1e-12 && abs(t.std_dev - std(good)) < 1e-12);
    assert(t.min_value == min(good) && t.max_value == max(good));
    assert(t.min_row == 9 && t.max_row == 4);
    assert(isequal(t.limits(:, 2)', [sum(good < 2) sum(good < 8)]));
    assert(isequal(t.limits(:, 3)', [sum(good >= 2) sum(good >= 8)]));
    assert(isequal(t.counts, arrayfun(@(b) sum(good >= 2 * b & good < 2 * b + 2), 0:4)));
    % Given no statistics argument, then the call works as before (no statistics).
    [plain, pst, none] = ricemath_unitsglue_call_batch('convert', v, 0, 0);
    assert(isempty(none) && isequaln(plain{1}, r{1}) && isequal(pst, st));
    % Given two parts, when merged, then the result equals the statistics of the joined input.
    opt = {'Summary', true, 'Limits', 3};
    [~, ~, a] = ricemath_unitsglue_call_batch('convert', v(1:4), 0, 0, opt{:});
    [~, ~, b] = ricemath_unitsglue_call_batch('convert', v(5:10), 0, 0, 'Summary', true, ...
                                              'Limits', 3, 'FirstRow', 4);
    [~, ~, w] = ricemath_unitsglue_call_batch('convert', v, 0, 0, 'Summary', true, 'Limits', 3);
    m = ricemath_unitsglue_merge_statistics(a{1}, b{1});
    for f = {'count', 'failed', 'min_row', 'min_value', 'max_row', 'max_value', 'limits'}
        assert(isequal(m.(f{1}), w{1}.(f{1})));
    end
    assert(abs(m.mean - w{1}.mean) < 1e-12 && abs(m.std_dev - w{1}.std_dev) < 1e-12);
    test_edge_cases();
end

function test_edge_cases()
    % Given an empty input or one element, then the result agrees with the Rust edge cases.
    [~, ~, e] = ricemath_unitsglue_call_batch('convert', zeros(1, 0), 0, 0, 'Summary', true);
    assert(e{1}.count == 0 && e{1}.failed == 0);
    assert(isnan(e{1}.mean) && isnan(e{1}.std_dev) && isnan(e{1}.min_value));
    [~, ~, o] = ricemath_unitsglue_call_batch('convert', 5, 0, 0, 'Summary', true);
    assert(o{1}.count == 1 && o{1}.mean == 5 && o{1}.min_row == 0 && isnan(o{1}.std_dev));
    [~, ~, f] = ricemath_unitsglue_call_batch('convert', NaN, 0, 0, 'Summary', true);
    assert(f{1}.count == 0 && f{1}.failed == 1);
end

%!test test_bulk_statistics()

% Example calls with normalized length and time units; angles are radians.
% Copyright (c) 2026 Kevin J. Rice
nu = ricemath.orbit.true_from_mean(1, 0.3);
fprintf('true_from_mean: %.12g\n', nu);
c2 = ricemath.orbit.stumpff_c2(single(0));
fprintf('stumpff_c2 (single): %.12g\n', c2);
transfer = ricemath.orbit.hohmann(1, 2, 1);
fprintf('hohmann: %.12g %.12g %.12g\n', transfer.dv1, transfer.dv2, transfer.tof);
initial = struct('r', [1; 0; 0], 'v', [0; 1; 0]);
state = ricemath.orbit.propagate(initial, 1, 1);
fprintf('propagate r: %.12g %.12g %.12g\n', state.r);
fprintf('propagate v: %.12g %.12g %.12g\n', state.v);
chaser = ricemath.orbit.cw_propagate(struct('r', [100; -250; 40], 'v', [0.2; -0.1; 0.05]), 0.00113, 1700);
fprintf('cw_propagate r: %.12g %.12g %.12g\n', chaser.r);
[value, err] = ricemath.orbit.eccentric_from_true(0, 1);
fprintf('eccentric_from_true error: %.12g %s %s\n', err.code, err.kind_name, err.field);

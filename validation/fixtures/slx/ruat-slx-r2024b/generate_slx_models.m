function generate_slx_models(outdir)
% Generate small, independent Simulink fixtures for read-only SLX inspection.
% These scripts are run only by the native MATLAB/Simulink acceptance workflow;
% the Rust reader never evaluates their contents.
if nargin < 1
    outdir = fileparts(mfilename('fullpath'));
end
outdir = char(outdir);
if ~exist(outdir, 'dir')
    mkdir(outdir);
end

gain = 'ruat_fixture_gain_gen';
sums = 'ruat_fixture_sum_gen';
for n = {gain, sums}
    if bdIsLoaded(n{1})
        close_system(n{1}, 0);
    end
end

load_system('simulink');
new_system(gain, 'ErrorIfShadowed');
set_param(gain, 'Solver', 'FixedStepDiscrete', 'FixedStep', '0.001', ...
    'StopTime', '0.020', 'SaveTime', 'on', 'ReturnWorkspaceOutputs', 'on');
add_block('simulink/Sources/Constant', [gain '/Vin'], ...
    'Value', '5', 'Position', [40 80 80 110]);
add_block('simulink/Math Operations/Gain', [gain '/Scale'], ...
    'Gain', '2', 'Position', [150 80 190 110]);
add_block('simulink/Sinks/Out1', [gain '/Vout'], 'Position', [270 80 300 110]);
add_line(gain, 'Vin/1', 'Scale/1', 'autorouting', 'on');
add_line(gain, 'Scale/1', 'Vout/1', 'autorouting', 'on');
save_system(gain, fullfile(outdir, 'ruat_fixture_gain.slx'));
close_system(gain, 0);

new_system(sums, 'ErrorIfShadowed');
set_param(sums, 'Solver', 'FixedStepDiscrete', 'FixedStep', '0.002', ...
    'StopTime', '0.010', 'SaveTime', 'on', 'ReturnWorkspaceOutputs', 'on');
add_block('simulink/Sources/Constant', [sums '/A'], ...
    'Value', '3', 'Position', [40 55 80 85]);
add_block('simulink/Math Operations/Add', [sums '/Total'], ...
    'Inputs', '++', 'Position', [150 90 190 140]);
add_block('simulink/Sinks/Out1', [sums '/Y'], 'Position', [350 100 380 130]);
add_block('simulink/Ports & Subsystems/Subsystem', [sums '/Plant'], ...
    'Position', [270 95 330 155]);
add_block('simulink/Sinks/Out1', [sums '/Y2'], 'Position', [380 190 410 220]);
add_line(sums, 'A/1', 'Total/1', 'autorouting', 'on');
add_line(sums, 'A/1', 'Total/2', 'autorouting', 'on');
add_line(sums, 'Total/1', 'Plant/1', 'autorouting', 'on');
add_line(sums, 'Plant/1', 'Y/1', 'autorouting', 'on');
add_line(sums, 'Total/1', 'Y2/1', 'autorouting', 'on');
add_block('simulink/Math Operations/Gain', [sums '/Plant/InnerGain'], ...
    'Gain', '10', 'Position', [190 95 230 125]);
% A new Subsystem starts with a pass-through In1 -> Out1 line. Replace it
% with the internal Gain, using the Subsystem block as add_line's scope.
delete_line([sums '/Plant'], 'In1/1', 'Out1/1');
add_line([sums '/Plant'], 'In1/1', 'InnerGain/1', 'autorouting', 'on');
add_line([sums '/Plant'], 'InnerGain/1', 'Out1/1', 'autorouting', 'on');
save_system(sums, fullfile(outdir, 'ruat_fixture_sum_subsystem.slx'));
close_system(sums, 0);

fprintf('generated ruat_fixture_gain.slx and ruat_fixture_sum_subsystem.slx\n');
end

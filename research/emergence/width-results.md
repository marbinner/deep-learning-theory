# Test 6 results — When does widening help?

Widening from 8 to 32 units reduced the average wait for the hidden triple in every primary endpoint comparison. At 1024 examples, continuing to train on noisy labels cost the wider model about 0.22 of the predictable gain relative to the narrow one. At 65536 examples, widening instead protected against a minority of late or unsuccessful runs. Matching the scale of the hidden updates changed the comparison at a fixed training budget.

This is a finite experiment on a hidden signed triple in a randomly rotated eight-dimensional cube. The signal and noise decomposition is exact. The two-term predictor is an empirical calibration. Its advantage over a rule based only on sample size was small on the primary tasks and did not carry over to the other flip rates.

## Design and checks

The [protocol](width.md) was committed at [4becd92f](https://github.com/marbinner/deep-learning-theory/commit/4becd92fd22080de9492acab97b7f8cb691c5aa6). The code and hash of the 5120 forecasts were recorded in [bd4e0539](https://github.com/marbinner/deep-learning-theory/commit/bd4e0539fee2aa5737e2f9466d73df0cede30dc5) before running the new training comparisons. See the [reproduction commands](README.md#test-6--choosing-the-width-and-intervening-on-the-labels).

There were 256 independent task seeds, each with one shared Gaussian prefix across widths. All 66560 scheduled trajectories have finite scores at all five checkpoints. All 32 grouped clone controls had zero maximum absolute difference over all vertices through all 4096 steps. The summary checked completeness, the two components of recovery, the paired signal variance, the step multipliers and identical scores through the label switch.

Each difference below subtracts the width-8 result from the width-32 result unless stated otherwise. Recovery is the fraction of the population half squared error improvement over zero that is achieved, relative to the best possible improvement. It is one at the regression function and can be negative. The main comparisons use independent noisy label set A and 4096 updates. Brackets show the middle 95% of 10000 resamples of whole tasks, with the same sampled indices for all paired conditions. They are descriptive. The protocol uses point estimates for the tests.

## Mean gain and individual outcomes

At β = 1/2 the mean reversed sign as predicted. At 16384 examples the wider model won **on average** even though it lost on about three quarters of individual tasks. It prevented some much larger losses. The last column compares 1024 wide updates with 4096 narrow ones. This holds the number of unit updates fixed.

| Activation | n | Gain at 8 | Gain at 32 | Difference [paired interval] | Widening loses | Equal work difference |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| ReLU | 1024 | 0.690 | 0.459 | −0.231 [−0.248, −0.213] | 97.3% | 0.001 [−0.016, 0.019] |
| ReLU | 16384 | 0.914 | 0.976 | 0.061 [0.035, 0.090] | 76.6% | 0.029 [0.001, 0.058] |
| ReLU | 65536 | 0.916 | 0.994 | 0.077 [0.049, 0.109] | 61.7% | −0.008 [−0.045, 0.029] |
| Smooth | 1024 | 0.737 | 0.517 | −0.220 [−0.229, −0.211] | 99.6% | −0.051 [−0.153, 0.027] |
| Smooth | 16384 | 0.945 | 0.983 | 0.038 [0.020, 0.059] | 77.0% | −0.257 [−0.320, −0.204] |
| Smooth | 65536 | 0.903 | 0.996 | 0.093 [0.063, 0.125] | 61.7% | −0.449 [−0.593, −0.343] |

The time statistic is the first update reaching ten percent recovery, capped at 4097. The miss column is the fraction never reaching this level by 4096. Below 90% measures a separate event at the final step.

| Activation | n | Time at 8 | Time at 32 | Ratio [paired interval] | Miss at 8 | Miss at 32 | Below 90% at 8 | Below 90% at 32 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ReLU | 1024 | 520.1 | 319.1 | 0.613 [0.537, 0.700] | 1.6% | 0.0% | 100.0% | 100.0% |
| ReLU | 16384 | 889.4 | 406.6 | 0.457 [0.406, 0.517] | 3.1% | 0.0% | 10.2% | 0.0% |
| ReLU | 65536 | 1051.8 | 491.8 | 0.468 [0.420, 0.523] | 3.5% | 0.0% | 11.7% | 0.0% |
| Smooth | 1024 | 569.1 | 486.0 | 0.854 [0.802, 0.910] | 0.0% | 0.0% | 100.0% | 100.0% |
| Smooth | 16384 | 1182.0 | 683.3 | 0.578 [0.533, 0.629] | 1.6% | 0.0% | 10.5% | 0.0% |
| Smooth | 65536 | 1580.3 | 832.4 | 0.527 [0.485, 0.573] | 5.1% | 0.0% | 15.6% | 0.0% |

## Changing the labels

At 1024 examples both activations met the prediction of at least 0.10 lower gain despite faster mean discovery. Widening increased sensitivity to the independent label draws, particularly in directions perpendicular to the true signed product. The estimated excess perpendicular variance exceeded half of the average disadvantage on A and B. The predictions of the wider model also tracked the individual label flips more strongly.

| Activation | ΔG on A | ΔG on A and B | Excess orthogonal variance | Extra flip alignment | ΔG after switch | ΔG with means throughout |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| ReLU | −0.2308 | −0.2284 | 0.2295 | 79.5 | 0.0287 | 0.0394 |
| Smooth | −0.2195 | −0.2247 | 0.2091 | 64.6 | 0.0038 | 0.0048 |

Here ΔG on A and B averages their paired differences. The switch replaced all labels by their exact conditional means **after the same first 1024 updates on A**, keeping input frequencies fixed. It removed more than half the original disadvantage, and the remaining mean difference favored width 32. The estimated changes in the gap were 0.260 [0.242, 0.278] for ReLU and 0.223 [0.213, 0.234] for smooth. This intervention requires the hidden target. It tests the role of continuing to train on the label noise. It does not isolate a single change in the learned representations.

## Late discovery and the hidden step

At 65536 examples both activations gained more than 0.03 and reduced mean time by more than 20%. The reduction in squared signal error accounted for more than half of the mean gain difference. So did the contribution of the pairs in which width 8 had yet to reach ten percent by 2048 steps, counting their signed differences and dividing by all 256 tasks. These two decompositions overlap.

| Activation | ΔG | Signal error reduction | Fraction late at 8 | Contribution from late pairs | Common time saved | Matched time saved |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| ReLU | 0.0772 | 0.0578 | 0.1250 | 0.0559 | 552.3 | 807.8 |
| Smooth | 0.0926 | 0.0755 | 0.2813 | 0.0873 | 735.6 | 1183.3 |

Common uses 32 units with the narrow step on all parameters. Matched multiplies just the hidden and bias steps by four, with the same 32 initial units as Common. It kept more than half the time saving in both cases. It also retained a final disadvantage at 1024 examples, a loss of 0.263 for ReLU and 0.334 for smooth. The copied network reproduces the narrow path under these same step multipliers. The independent additional units change the distribution of learned signal and failure rates even after this control.

At 65536 examples and **equal unit updates**, the ordinary smooth wide model lost 0.449 on average, whereas the matched wide model gained 0.058 [0.023, 0.094]. The analogous ReLU differences were −0.008 and 0.071 [0.043, 0.103]. For smooth at the wide budget of 1024 steps, the fraction still missing ten percent was 23.4% for both the ordinary wide model and Common, and 0.4% for Matched. This comparison was measured separately from the predictions for 4096 updates. Its magnitude motivates a follow-up test.

## Forecasts

The predicted effect is the estimated reduction in late-discovery cost minus the estimated additional cost of label noise. The table compares mean predictions with mean paired effects. The transfer conditions change β at the same task seeds and use the same uniforms to generate flips. They test a change in label reliability within this task family.

| β | n | ReLU forecast | Observed | Smooth forecast | Observed |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0.5 | 1024 | −0.2112 | −0.2308 | −0.2289 | −0.2195 |
| 0.5 | 2048 | −0.0842 | −0.1056 | −0.1100 | −0.0992 |
| 0.5 | 4096 | −0.0028 | −0.0061 | −0.0450 | −0.0236 |
| 0.5 | 8192 | 0.0484 | 0.0257 | 0.0071 | −0.0004 |
| 0.5 | 16384 | 0.0747 | 0.0614 | 0.0838 | 0.0380 |
| 0.5 | 65536 | 0.1201 | 0.0772 | 0.1896 | 0.0926 |
| 0.375 | 2048 | −0.1998 | −0.2202 | −0.2295 | −0.1947 |
| 0.375 | 8192 | 0.0363 | 0.0557 | −0.0157 | 0.0092 |
| 0.625 | 2048 | −0.0328 | −0.0351 | −0.0542 | −0.0183 |
| 0.625 | 8192 | 0.0388 | 0.0361 | 0.0099 | 0.0069 |

On the primary cells the sign was correct in 11 of 12, with mean absolute error 0.0262 versus 0.0817 predicting zero and 0.0956 using only the delay estimate. On the transfer cells it was correct in 7 of 8 with mean absolute error 0.0179 versus 0.0720 and 0.0828 respectively. Both passed the prespecified sign and error thresholds. Both sign mistakes were on smooth networks at 8192 examples. The largest primary magnitude error was an overestimate of about 0.097 for the smooth network at 65536 examples. Small cell-mean errors do not imply accurate predictions for individual tasks.

## Choosing a model before training

Each column gives an equal-weight mean over settings within each task, followed by an average over tasks. The first four rows describe the frozen rule. Each subsequent row is its gain minus the gain of a baseline. The size rule uses width 8 through 4096 examples and width 32 above that. A hindsight tie counts as a best choice.

| Comparison | Primary | Transfer |
| --- | ---: | ---: |
| Chosen gain | 0.9037 [0.9002, 0.9068] | 0.8732 [0.8641, 0.8803] |
| Chose 32 | 0.3688 [0.3555, 0.3822] | 0.2539 [0.2393, 0.2690] |
| Chose a best model | 0.7090 [0.6966, 0.7217] | 0.7295 [0.7124, 0.7466] |
| Gap to hindsight | 0.0094 [0.0071, 0.0119] | 0.0215 [0.0155, 0.0295] |
| Over always 8 | 0.0268 [0.0183, 0.0360] | 0.0122 [0.0059, 0.0195] |
| Over always 32 | 0.0593 [0.0559, 0.0626] | 0.0572 [0.0482, 0.0644] |
| Over earlier forecast | 0.0247 [0.0212, 0.0282] | 0.0305 [0.0254, 0.0354] |
| Over size rule | 0.0022 [0.0002, 0.0044] | −0.0013 [−0.0042, 0.0015] |
| Over delay alone | 0.0593 [0.0559, 0.0626] | 0.0572 [0.0482, 0.0644] |

The primary comparison favored the rule over every specified baseline, but the improvement over the size rule was only 0.0022. The transfer mean relative to that baseline was slightly negative, with the interval spanning zero. The successful aggregate sign forecasts give little reason by themselves to choose a width for an individual task over this inexpensive baseline.

## Signal distribution at 4096 updates

The signal coefficient is the projection of the predictor divided by β onto the unit signed product. One means the correct amplitude. The percentiles are order statistics at zero-based positions 25, 127 and 230. All rows use β = 1/2 and A.

| Activation | n | Schedule | Gain | Miss | Below 90% | Signal P10 | Median | P90 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ReLU | 1024 | Narrow | 0.690 | 1.6% | 100.0% | 0.847 | 0.961 | 1.051 |
| ReLU | 1024 | Wide | 0.459 | 0.0% | 100.0% | 0.895 | 0.965 | 1.041 |
| ReLU | 1024 | Common | 0.454 | 0.0% | 100.0% | 0.900 | 0.966 | 1.041 |
| ReLU | 1024 | Matched | 0.427 | 0.0% | 100.0% | 0.901 | 0.970 | 1.056 |
| ReLU | 16384 | Narrow | 0.914 | 3.1% | 10.2% | 0.925 | 0.995 | 1.014 |
| ReLU | 16384 | Wide | 0.976 | 0.0% | 0.0% | 0.981 | 1.000 | 1.016 |
| ReLU | 16384 | Common | 0.976 | 0.0% | 0.0% | 0.982 | 1.001 | 1.017 |
| ReLU | 16384 | Matched | 0.965 | 0.0% | 0.0% | 0.977 | 0.996 | 1.014 |
| ReLU | 65536 | Narrow | 0.916 | 3.5% | 11.7% | 0.916 | 0.997 | 1.007 |
| ReLU | 65536 | Wide | 0.994 | 0.0% | 0.0% | 0.989 | 0.999 | 1.009 |
| ReLU | 65536 | Common | 0.994 | 0.0% | 0.0% | 0.988 | 0.999 | 1.009 |
| ReLU | 65536 | Matched | 0.992 | 0.0% | 0.0% | 0.989 | 0.999 | 1.007 |
| Smooth | 1024 | Narrow | 0.737 | 0.0% | 100.0% | 0.904 | 0.979 | 1.058 |
| Smooth | 1024 | Wide | 0.517 | 0.0% | 100.0% | 0.897 | 0.971 | 1.054 |
| Smooth | 1024 | Common | 0.517 | 0.0% | 100.0% | 0.902 | 0.973 | 1.050 |
| Smooth | 1024 | Matched | 0.402 | 0.0% | 100.0% | 0.917 | 0.986 | 1.071 |
| Smooth | 16384 | Narrow | 0.945 | 1.6% | 10.5% | 0.869 | 0.998 | 1.015 |
| Smooth | 16384 | Wide | 0.983 | 0.0% | 0.0% | 0.981 | 1.000 | 1.016 |
| Smooth | 16384 | Common | 0.983 | 0.0% | 0.0% | 0.981 | 1.001 | 1.016 |
| Smooth | 16384 | Matched | 0.978 | 0.0% | 0.0% | 0.981 | 1.000 | 1.017 |
| Smooth | 65536 | Narrow | 0.903 | 5.1% | 15.6% | 0.647 | 0.997 | 1.008 |
| Smooth | 65536 | Wide | 0.996 | 0.0% | 0.0% | 0.989 | 0.999 | 1.008 |
| Smooth | 65536 | Common | 0.996 | 0.0% | 0.0% | 0.989 | 0.999 | 1.008 |
| Smooth | 65536 | Matched | 0.996 | 0.0% | 0.0% | 0.990 | 1.000 | 1.009 |

## Runtime and reproducibility

Single-thread mean milliseconds per task for the first 32 tasks on a shared CPU are shown below. Both initial forecasts are timed together. Training times are separate and exclude generation, compression and population scoring. These values depend on the machine. Matching unit updates was a useful cost proxy here, with different wall time across activations.

| Activation | n | Both forecasts | Narrow 4096 | Wide 1024 | Wide 4096 |
| --- | ---: | ---: | ---: | ---: | ---: |
| ReLU | 1024 | 0.50 | 63.2 | 56.4 | 229.2 |
| ReLU | 65536 | 0.77 | 65.6 | 59.5 | 232.5 |
| Smooth | 1024 | 0.68 | 85.1 | 90.3 | 360.6 |
| Smooth | 65536 | 1.42 | 87.0 | 94.1 | 370.3 |

SHA-256 of the four deterministic files in this run follows. The timing file is machine-dependent. A score differing in the last bit may change a hash. The small experiment in the wiki checks with the stated tolerances.

```text
e457f8f9ec7f69ad3ca815cc21bcf1e5184ac0d143c1ce92c7a2d7267f15e426  width-forecast.csv
3155237b845e9b7fb70ce39f5450acc31129da34d945cd71a5b66d154b9f7617  width-clones.csv
2dc205d998e6af4ef8a30b714b1fd92b6c70e251bd15f206e2ee611143147d92  width-score.csv
f8361e030b3161f56164da2969ad09111a9e1e31e2d1cbd8fe9501e141d9549d  width-summary.csv
```

The full panel is separate from the small experiment in repository checks. There are only 256 support points, the optimization is full-batch, and the target belongs to a very special family. These results give no guarantee on different tasks, costs, widths, or training horizons.

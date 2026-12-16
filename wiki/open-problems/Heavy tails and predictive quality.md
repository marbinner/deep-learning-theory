---
type: open-problem
summary: "When does the tail exponent of a layer's weight spectrum predict test error after controlling for model depth, layer shape and weight scale?"
home: "[[Open problems]]"
prerequisites: ["[[Heavy-tailed self-regularization]]"]
status: open
review: draft
---

> [!open]
> For a layer's weight matrix, when does the power-law exponent of its eigenvalue spectrum predict the network's test error after controlling for the depth and architecture of the network, the shape of the layer and the scale of its weights — and when is its apparent association with test error produced or reversed by those confounds?

> [!notation]
> - $\alpha$ — the power-law exponent of the eigenvalue spectrum of a layer's normalized weight correlation matrix, as in [[Power-law exponent of a weight spectrum]].
> - $\hat{\alpha}$ — the weighted power-law exponent of [[martin2021postmortem]]: the average over layers of each layer's exponent times the logarithm of its largest eigenvalue.
> - $\mathbf{W}$ — the weight matrix of one layer of the network.
> - $\mathbf{X}$ — the normalized correlation matrix $\frac{1}{N}\mathbf{W}^{\top}\mathbf{W}$ of a layer's weight matrix.
> - $N$ — the number of input units of the layer.

## The question

No source states this question as a single conjecture, so this page writes no conjecture of its own and no statement note carries `status: open`. On this page's reading, what is missing is a setting that separates a layer's spectral exponent from the quantities that vary with it across realistic networks and training runs. The empirical work behind [[Heavy-tailed self-regularization]] fits a power law to the empirical spectral density of each layer's normalized correlation matrix and reads the fitted exponent $\alpha$ as a shape parameter of the layer; a smaller exponent is read as more implicit self-regularization and, in many model series, as a marker of higher test accuracy ([[martin2018implicit]]; [[martin2020predicting]]). The question is when that reading holds as a prediction of test error once the network's depth and architecture, the layer's aspect ratio and the scale of its weight matrix are fixed or accounted for.

[[martin2021postmortem]] reports a Simpson's paradox in the contest corpus. That paper separates the weighted exponent $\hat{\alpha}$ into a shape metric, the mean exponent over layers, and a scale metric, the mean logarithm of the largest eigenvalue over layers, and finds that on a corpus of contest models the two metrics can have opposite associations with test accuracy within fixed-depth subgroups and can both reverse when models of different depths are pooled (Section 4.2). Its "shape" is an average of exponents across whole models and its "scale" is an average of log spectral norms across whole models; its corpus varies depth between subgroups and solver and regularization hyperparameters within them, and its weight matrices still differ in shape within a subgroup (Section 2). It does not isolate the exponent of a single layer from that layer's aspect ratio, nor does it retrain models to vary the exponent alone; the layer exponent itself is scale-invariant ([[martin2021postmortem]], Section 4.3; Appendix A). What a precise statement would need is therefore a conditional relationship — how test error depends on a layer's exponent given its aspect ratio, its weight scale, the architecture and the training setup — together with a condition on that setup under which the relationship holds. Nothing in the papers on this page states such a condition.

## What is known

The starting observation is that trained weight matrices have heavy-tailed spectra.

![[The weight matrices of trained networks have heavy-tailed eigenvalue spectra]]

For a layer with weight matrix $\mathbf{W}$, the source forms the normalized correlation matrix of its weight matrix, $\mathbf{X}=(1/N)\mathbf{W}^{\top}\mathbf{W}$, histograms the eigenvalues and fits the tail with a power law, the exponent being the [[Power-law exponent of a weight spectrum|power-law exponent]] $\alpha$; across production-scale pretrained vision and language models most fitted exponents lie between 2 and 4 ([[martin2018implicit]]). The spectrum is observed at a snapshot of the trained weights, and no source derives why training would produce a power-law tail.

Across series of pretrained models, the exponent tracks reported test accuracy.

![[A smaller power-law exponent of the weight spectra tracks a higher test accuracy]]

This is a correlation across models of one series whose depths differ, and across series whose architectures and datasets also differ; the source reports no variation of training recipes within a series. On the larger ResNet series the weighted exponent gives the best fit of the four metrics the source compares, while on smaller VGG and DenseNet series the log spectral norm is best ([[martin2020predicting]], Section 2.2, Table 1), and across 108 pretrained models the fits range from good to uncorrelated (Section 2.4, Table 3). The source treats the smaller exponent as a marker of stronger implicit self-regularization and does not claim that changing only the exponent would change the test error.

One controlled single-knob experiment moves the spectrum and the test accuracy together.

![[A trained network with a smaller batch size has a more heavy-tailed spectrum and a higher test accuracy]]

On MiniAlexNet trained on [[CIFAR-10]], lowering the batch size from 500 to 2 moves the spectral densities from Random-like to a shape consistent with Heavy-Tailed while the test accuracy rises ([[martin2018implicit]], Section 7). It is one small network on one dataset, the phase of the spectrum is read visually and the fitted exponent is not reported per batch size, and the same knob changes the gradient noise, the number of optimization steps and the effective learning rate at once.

More recently, a corpus deliberately built to vary depth and regularization hyperparameters shows that the association of each component metric with test accuracy depends on how the models are grouped.

![[The power-law exponent and the log spectral norm reverse their association with test accuracy when models of different depth are pooled]]

Within every fixed-depth subgroup of the Task1 and Task2 contest models the mean exponent falls and the mean log spectral norm rises with test accuracy, the source reports with some poor fits and one possible exception it argues is overtrained; when all depths of Task2 are pooled both trends reverse ([[martin2021postmortem]], Section 4.2). The source reads the discrepancy as a Simpson's paradox and offers as a plausible hypothesis, which it says requires a causal explanation beyond the scope of the paper, that scale metrics track coarse architectural changes such as depth while shape metrics track fine solver-hyperparameter changes (Section 4.3; Appendix F).

Combining the exponent with the spectral scale removes the reversal in that corpus.

![[The weighted power-law exponent removes the Simpson's paradox of its scale and shape components on the contest models]]

Weighting each layer's exponent by the logarithm of its largest eigenvalue removes the Task2 reversal in the contest data ([[martin2021postmortem]], Section 4.3, Figure 7). Because the weight is a scale, the resulting quantity is not a pure shape metric: the source itself reads it either as a scale-corrected shape metric or as an exponent-weighted scale metric.

The one intervention that trains toward the exponent itself is a layer-wise learning-rate schedule.

![[A layer-wise learning-rate schedule that balances the spectral exponent improves test accuracy]]

Training with a per-layer rate linear in each layer's Hill-estimated exponent beats tuned cosine-annealing and, in almost all settings, spectral-norm regularization on VGG, ResNet and WideResNet image-classification tasks ([[zhou2023temperature]], Section 4.2). What the schedule drives is a balance of relative layer exponents, not a monotone decrease of a single exponent toward zero: layers with a larger exponent receive a larger rate and those with a smaller exponent a smaller one. The source compares the exponent with other layer-wise metrics of the same program, including spectral norm, and with LARS, a per-layer schedule based on the trust ratio rather than a spectral metric, but not with a per-layer schedule tuned layer by layer to the accuracy target without a spectral metric, and it offers no theorem connecting the exponent to test error ([[zhou2023temperature]], Sections 3 and 4.2, and Figure 7).

These results leave the question open in two directions. The correlational results show that an aggregated exponent predicts accuracy in some series and within some fixed-depth subgroups, and that its sign can reverse under pooling ([[martin2020predicting]]; [[martin2021postmortem]]). The interventional and batch-size results show that moving training also moves the spectrum and accuracy together in small settings ([[martin2018implicit]]; [[zhou2023temperature]]). Neither gives a condition under which one layer's exponent predicts the network's test error after its aspect ratio and weight scale are controlled.

## What a solution would have to show

A solution would have to put the exponent and the confounds in one setting. A controlled experiment would train a family of networks that holds the data, architecture, depth, layer aspect ratios, initialization, optimizer and schedule fixed while changing only the spectral shape — for instance by a penalty, an initialization or a per-layer update rule that moves the fitted exponent without moving the spectral norm or the rank — and measure test error across seeds and hyperparameter values. A theorem would instead fix a model class and training rule, express a layer's exponent or its tail index as a parameter of the training dynamics, and bound or compute the generalization error as a function of that exponent and of the layer's aspect ratio and weight scale, with the other parts of the setup explicit.

The statement would have to be layer-level and conditional, not only an average over a model. In the existing work the predictor is mostly a model-level average of per-layer exponents ([[martin2020predicting]]; [[martin2021postmortem]]), and the scale is a model-level average of log spectral norms; the contest corpus varies depth between subgroups while weight matrices within a subgroup can still differ in shape ([[martin2021postmortem]], Section 2). A solution would need to say whether the predictive relation holds for a single layer given its aspect ratio and $\lambda_{\max}$ and, if it does, how the per-layer effects combine into a prediction for the network. It would also need to separate prediction from causation: showing that the exponent lowers test error when changed, rather than merely that both reflect the same training history, is a different claim from showing that the exponent is a useful quality metric on pretrained models.

Finally, a solution would have to say how the observational reading of the exponent as a marker of better generalization fits with the training rule that treats a smaller layer exponent as relatively overtrained and lowers its rate. The pretrained-model and contest-subgroup comparisons read a smaller mean exponent as better ([[martin2020predicting]]; [[martin2021postmortem]]), while the balancing schedule assigns a larger learning rate to a layer with a larger PL_Alpha_Hill and a smaller learning rate to a layer with a smaller one, balancing relative layer training without aiming at an optimal exponent ([[zhou2023temperature]], Section 3). The sources report these trends in different settings; no statement on this page says which of them survives once depth, layer shape and weight scale are held fixed.

## Approaches tried

- **Fitting spectra across pretrained model series.** [[martin2018implicit]] applied the power-law fit of weight-matrix spectra and reported exponents in $[2,4]$ for more than $80\%$ of production layers; [[martin2020predicting]] regressed reported test accuracies on the weighted exponent and on norm-based metrics across model series. It went as far as rank correlations within series and across a corpus of 108 models, where fits vary from good to uncorrelated. It stopped at an uncontrolled comparison of models that differ in architecture, data and training recipe at once and reported no retraining that separates the exponent from those choices.
- **Varying one training knob on a small network.** [[martin2018implicit]] changed only the batch size of MiniAlexNet on CIFAR-10 and followed the spectral phase and test accuracy across batch sizes from 500 to 2. It exhibited the phase sequence and a rise in accuracy at small batches, but on one small network, with the phase read visually and no per-batch fitted exponent; batch size also changes the number of steps, gradient noise and effective learning rate, so the exponent is not varied alone (Section 7).
- **Stratifying a heterogeneous corpus by depth and hyperparameters.** [[martin2021postmortem]] split a contest corpus of approximately 150 models into fixed-depth subgroups, compared scale and shape metrics within and across subgroups, found the Task2 Simpson's paradox, and showed that the weighted exponent removes it. It went as far as showing that grouping changes the sign of the association for both component metrics on that corpus. It stopped at a correlational analysis of model-level averages with no retraining, no controlled variation of a single layer's aspect ratio or weight scale, and no test of why the weighting corrects the reversal beyond the complementary interpretation of shape and scale (Sections 4.2 and 4.3).
- **Training toward a balanced exponent.** [[zhou2023temperature]] assigned each layer a learning rate linear in its Hill-estimated spectral exponent and tested the resulting schedule across several networks and image datasets. It went as far as an intervention that moves the layer-wise exponents and improves test accuracy against tuned baselines, and its ablation compared the exponent with spectral norm and the weighted exponent (Figure 7). It stopped short of a baseline of per-layer learning rates tuned to the accuracy target without an exponent (LARS uses a trust-ratio rule instead), of a mechanism connecting the balanced exponent to generalization, and of a controlled separation of the exponent from the spectral norm and layer shape; the argument is the empirical motivation of Section 3 rather than a theorem.

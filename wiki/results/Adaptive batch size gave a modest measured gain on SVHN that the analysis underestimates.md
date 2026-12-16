---
type: result
summary: A batch size schedule that tracks the square root of the noise scale was measured on SVHN with SGD, where it gave a modest visible gain over fixed batch sizes and appeared to lower the fewest steps by more than the analysis predicted.
rigor: empirical
provenance: published
source: "[[mccandlish2018empirical]]"
locator: "Appendix D.2, Figure 16"
about: "[[Critical batch size]]"
models: []
architectures: ["[[Convolutional networks]]"]
assumes: ["[[Stochastic gradient descent (definition)]]", "[[SVHN]]"]
unreported: [initialization, objective, regime]
review: draft
---

On SVHN with a convolutional network trained by [[Stochastic gradient descent (definition)|SGD]], setting the batch size at every point of the run to $B = \sqrt{r \mathcal{B}_{\mathrm{simple}}}$, with the simplified noise scale $\mathcal{B}_{\mathrm{simple}}$ measured periodically, and a learning rate taken from the same fitted relation between the learning rate and the batch size that the fixed-batch runs used, gave a modest but visible improvement in training efficiency over fixed batch sizes on the tradeoff between the number of optimizer steps and the number of examples processed. The adaptive runs appear to have reached a smaller $S_{\min}$ in the large-batch regime, the fewest optimizer steps any batch size reaches, which the analysis did not anticipate; the gain the analysis does predict for this run is small, since the measured critical batch size of the fixed-batch runs is well fitted by a constant times the square root of the number of steps taken, which gives $\gamma_{\mathrm{run}} = 24/25$ in the formula of [[A batch size schedule is optimal when the batch is proportional to the square root of the noise scale]] and so a predicted efficiency gain of around 4%. The source says the benefits visible in some cases appear too large to be fully explained by that analysis.

```quote
Figure 16: Left: We compare training using an adaptive batch size (data points) to the hyperbolic fit to Pareto fronts at fixed batch size (lines). We note a modest but visible improvement to training efficiency. Adaptive batch sizes appear to decrease the minimum number of optimization steps $S_{{\rm min}}$, which was not anticipated by theoretical analysis. [...] The benefits visible in Figure 16 in some cases appear too large to be fully explained by this analysis.
```

## Method

The measurement is the case study of Appendix D.2 of the source, and the numbers come from its Figure 16: a simple CNN classifier on the extended SVHN dataset, several values of the free constant $r$ of the schedule, and the hyperbolic fits to the Pareto fronts of the fixed-batch runs as the comparison (Appendix D.2). The learning rate of both the fixed and the adaptive runs came from one fitted relation between the learning rate and the batch size, so the adaptive runs also used a corresponding adaptive learning rate, and no learning-rate schedule was tried (footnote 18 of the source). The measured critical batch sizes of the fixed-batch SVHN runs are well fitted by a constant times the square root of the number of steps taken in the limit of a very large batch, which with Equation D.5 of the source gives $\gamma_{\mathrm{run}} = \left( \int \mathrm{d}s \sqrt[4]{s} \right)^2 / \left( s \int \mathrm{d}s \sqrt{s} \right) = 24/25$, an efficiency gain of around 4% (Appendix D.2, Equation D.7).

## Remarks

- The improvement is reported in Figure 16 of the source and in the sentences around it (Appendix D.2): "Figure 16: Left: We compare training using an adaptive batch size (data points) to the hyperbolic fit to Pareto fronts at fixed batch size (lines). We note a modest but visible improvement to training efficiency. Adaptive batch sizes appear to decrease the minimum number of optimization steps $S_{{\rm min}}$, which was not anticipated by theoretical analysis." and "We see that adaptive training produces a modest efficiency benefit." (where the last sentence runs into its own footnote).
- The comparison is not controlled: the source says it is challenging to provide a fair comparison between fixed and adaptive batch size training, and that the adaptive runs carry a learning rate that changes with the batch size, with no learning-rate schedule tried (footnote 18 of the source, Appendix D.2).
- Several runs at several values of $r$, on one dataset, with one optimizer and one model class. The source says it would be interesting to study adaptive batch size training on other datasets (Appendix D.2). The source names the dataset and the model class of the SVHN runs ("We train a simple CNN image classifier on the extended SVHN dataset", Section 3.2, and Figure 6), and the dataset and its ten-digit classification task are assumed as [[SVHN]].
- The source names two candidates for the unexplained part of the gain without deciding between them: the adaptive schedule also warms up the learning rate, and it keeps a larger and more consistent proportion of gradient noise during training (Appendix D.2).
- The noise scale used here is the simplified one of [[Gradient noise scale]], which drops the Hessian and is the sum of the variances of the per-example gradient components divided by the squared norm of the gradient.
- The symbol $\gamma_{\mathrm{run}}$ is the factor of Appendix D.1 of the source; the wiki uses $\gamma$ for the noise scale of an SGD trajectory ([[Noise scale of the SGD trajectory]]), so this note gives the source's symbol a subscript.

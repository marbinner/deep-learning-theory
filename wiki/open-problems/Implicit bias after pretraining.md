---
type: open-problem
summary: "What property of the pretrained weights decides which interpolating solution gradient descent selects on a new task?"
home: "[[Open problems]]"
prerequisites: ["[[Implicit bias]]", "[[Diagonal linear network]]"]
models: ["[[Diagonal linear network]]"]
status: open
review: draft
---

> [!open]
> What property of the pretrained weights decides which interpolating solution gradient descent selects on a new task?

The page is about the selection made when a model trained on one task is fine-tuned on another, in the overparameterized setting where many parameter values fit the new training data. The question matters because fine-tuning is where pretrained knowledge is turned into a solution for the downstream task, and different interpolants can have very different sample efficiency and generalization. The existing answers come from diagonal linear networks, where the selected interpolant can be characterized exactly: [[lippl2024inductive]] and [[anguita2026theory]] derive an explicit separable penalty when pretraining and fine-tuning start with a zero-output predictor, and [[decleves2026statistical]] derives a leading penalty when fine-tuning starts from a fixed nonzero pretrained predictor.

## The question

What summary of the pretrained weights determines which of the many interpolating solutions gradient descent or gradient flow selects on a new task, and through what quantity does it act? The question asks for a map from the pretrained weight configuration, the downstream data and the training procedure to the selected interpolant. A complete answer in the setting of a theorem would give either an explicit variational objective whose minimizer is the selected interpolant and whose dependence on the pretrained weights is transparent, or a dynamical characterization that says which intermediate point or limit is reached and how the pretrained weights change it.

No cited source states this question for general nonlinear networks as a precise conjecture. The results below are theorems for two-layer diagonal linear networks, where the weights parameterize a linear predictor, and the papers report experiments in deep networks without proving the theory there. Two distinctions organize what is known. First, the predictor at the start of fine-tuning may be reset to zero and rebalanced, so pretrained information enters only through hidden weight scales and the pretrained predictor used to set the penalty ([[anguita2026theory]]), or the predictor may remain nonzero, so its signed coordinates are the reference point of the dynamics ([[decleves2026statistical]]). Second, the terminal interpolant is a different object from the early part of the trajectory when labels are noisy, because the terminal interpolant may overfit ([[decleves2026statistical]], Section 4.2).

## What is known

### A penalty set by the pretrained predictor and the initialization scales

The first exact characterization covers pretraining followed by fine-tuning in a diagonal linear network with gradient flow on the squared loss. After pretraining, the two pathways are rebalanced so that the predictor at the start of fine-tuning is zero, and the readout is reinitialized at a fixed scale. Under this setup, the fine-tuning solution minimizes a separable penalty whose coordinate scale depends on the pretrained predictor and on the absolute, relative and readout scales of the initialization.

![[The fine-tuning interpolant minimizes a penalty set by the pretrained predictor and initialization scales]]

The theorem is stated for arbitrary pretraining and fine-tuning data in this model, so it does not restrict the data distribution, the target or the sizes. What it adds to the question is that the selected interpolant depends on the pretrained task through the pretrained predictor $\hat\beta_{\mathrm{PT}}$ and on the hidden-layer relative scales $\kappa_{\mathrm{PT},j}$, even though in a diagonal linear network the relative scale does not change the implicit bias of pretraining itself ([[anguita2026theory]], Section 4.1). The paper notes that its result extends the earlier special case of [[lippl2024inductive]], which had infinitesimal pretraining weights, zero relative scales and zero readout reinitialization scale, to the full range of initialization scales ([[anguita2026theory]], Section 4.1).

### Two coupled measures of the penalty

Two local exponents summarize what the fine-tuning penalty does: one says how strongly it favors sparsity of a fine-tuned coefficient, and the other says how strongly it changes with the magnitude of a pretrained coefficient.

![[Order of an implicit penalty]]

![[Pretraining dependence of an implicit penalty]]

The two exponents cannot be varied independently.

![[The order and pretraining dependence of the fine-tuning penalty trade off]]

The trade-off says that moving the penalty towards the sparse, $\ell_1$-like end reduces the room for dependence on the pretrained coefficients, and conversely that stronger inverse dependence on pretraining pushes the penalty towards the $\ell_2$-like end. [[lippl2024inductive]] had found the equality case of this trade-off for infinitesimal pretraining weights; [[anguita2026theory]] establishes the inequalities across the full initialization spectrum. The source uses the pair to organize four fine-tuning regimes and combines the penalty with a non-rigorous replica calculation to predict generalization error as a function of task overlap and data scale ([[anguita2026theory]], Sections 4.2 and 5). The exact theorems are about the penalty; the generalization predictions of that paper rely on the replica method.

### A nonzero pretrained predictor and its signed support

A different starting point keeps the pretrained predictor nonzero. The diagonal linear network is written with one product weight per coordinate, and fine-tuning is initialized at a fixed pretrained predictor $\beta^0$ with a layer imbalance that is sent to zero. The conserved imbalance makes the end-to-end predictor follow a mirror flow; if the flow converges to an interpolator, that interpolator minimizes the Bregman divergence from $\beta^0$ ([[decleves2026statistical]], Section 3.2). The potential of that divergence is the hyperbolic entropy, with its scale set by the layer imbalance:

![[Hyperbolic entropy]]

In the small-imbalance limit, the leading term of that divergence is an explicit penalty on the fine-tuned predictor. It depends on the signed support of $\beta^0$ and not on the magnitudes of its coordinates.

![[The leading implicit bias of fine-tuning depends on the signed support of the pretrained predictor]]

On a coordinate inherited from pretraining, a coefficient that keeps the pretrained sign has zero leading-order cost, while one that reverses the sign costs twice its magnitude; coordinates outside the inherited support pay the usual $\ell_1$ cost. The source stresses that the leading penalty does not distinguish true inherited coordinates from inherited false positives, and that it is not invariant to sign changes, in contrast to the zero-predictor setting of [[lippl2024inductive]] ([[decleves2026statistical]], Section 4.1).

This signed-support penalty has a statistical consequence in noiseless sparse regression with a Gaussian design.

![[A correctly signed pretrained support reduces the sample size for noiseless sparse recovery]]

The sample-size bound shows what part of the pretrained predictor helps. Correctly signed true coordinates inherited from pretraining avoid the logarithmic cost in $r_0 \log d$, where $r_0$ counts true coordinates that are missing or inherited with the wrong sign. Inherited false positives still enter through $f_0$, the size of the extra support on which the penalty does not encourage sparsity, so the guarantee includes them rather than removing them ([[decleves2026statistical]], Sections 4.1 and 4.2). The paper also compares this guarantee with a weighted Lasso estimator that uses the pretrained support explicitly ([[decleves2026statistical]], Section 4.4). With noisy labels, the source observes that the terminal interpolant overfits and analyses early stopping along the trajectory instead, under a balanced low-noise regime and an ideal stopping rule ([[decleves2026statistical]], Section 4.2).

## What a solution would have to show

A solution for deep nonlinear networks would have to identify the quantity carried by pretrained weights that controls the selected downstream solution, and state how the downstream data, loss and optimizer enter it. The present theorems are for two-layer diagonal linear networks, where the predictor is linear and the only parameters are coordinatewise products. In a nonlinear network, features change during fine-tuning and the pretrained weights are not summarized by a single vector of predictor coefficients; whether the relevant object is a signed support, a relative layer scale, a hidden representation or a penalty induced by the whole path is exactly what the general question asks. The known settings treat signs differently: [[decleves2026statistical]] contrasts its signed penalty with the zero-predictor penalty of [[lippl2024inductive]], which is invariant to coordinate sign changes ([[decleves2026statistical]], Section 4.1).

A solution would also have to separate two questions that the results above mostly keep apart. One is which interpolant is selected at convergence, which is what the separable penalties characterize. The other is which intermediate iterate of the fine-tuning trajectory is useful when labels are noisy, where the terminal interpolant can overfit and the guarantee depends on a stopping rule ([[decleves2026statistical]], Section 4.2). The source states that its noisy guarantees use an ideal or calibrated stopping rule, that the additional $r_0^2 + r_0 f_0$ terms in its sample-size bound may be removable, and that quantitative guarantees for finite layer imbalance $\mu > 0$ and correlated designs remain open ([[decleves2026statistical]], Sections 4.2 and 5). On the generalization side, the analytic error predictions of [[anguita2026theory]] come from the non-rigorous replica method ([[anguita2026theory]], Section 4.2).

Finally, a solution would have to make predictions that survive in architectures where the diagonal linear model is only a cartoon. Both the earlier weight-rescaling experiments of [[lippl2024inductive]] and the ResNet and transformer experiments of [[anguita2026theory]] report effects of rescaling network weights: Anguita et al. scale the initialization in ResNets and the initial embedding weights in Transformers, and rescale the final classification layer of ResNets during fine-tuning, while the authors of the latter state that their theory is for a two-layer diagonal model and that the experiments use nonlinear residual networks with normalization and do not explicitly control sparsity and feature overlap ([[anguita2026theory]], Section 6 and Appendix D).

## Approaches tried

**Exact implicit penalties in diagonal linear networks.** [[lippl2024inductive]] derived penalties for multi-task learning and pretraining followed by fine-tuning in diagonal linear networks, including the special case of infinitesimal pretraining weights with a reinitialized readout, and introduced the order and feature-dependence measures. [[anguita2026theory]] extended the pretraining–fine-tuning penalty to all absolute, relative and readout initialization scales, proved the trade-off between order and pretraining dependence, and combined the penalty with replica theory for generalization error. Both derive explicit penalties and characterize their dependence on the pretrained or auxiliary coefficient in the diagonal model; Lippl and Lindsey additionally prove a penalty for explicit $\ell_2$ regularization of the weight change from the pretrained initialization in ReLU networks, and prove that the order plus the feature dependence equals one for both their diagonal-linear and ReLU penalties ([[lippl2024inductive]], Section 3.3 and Proposition 4). The authors describe the ReLU penalty as a proxy for the implicit bias of gradient descent rather than a characterization of it.

**Mirror flow from a nonzero pretrained predictor.** [[decleves2026statistical]] takes a different route: it keeps the pretrained predictor fixed and nonzero, writes the dynamics as a mirror flow for the hyperbolic entropy, and takes the vanishing-imbalance limit to obtain a signed-support penalty and noiseless recovery guarantees. It compares the guarantee with a weighted Lasso benchmark, and it extends the analysis to noisy observations through early stopping along the limiting trajectory. It went as far as explicit recovery bounds and a sample-size comparison with weighted Lasso in sparse Gaussian linear regression; it stopped at independent Gaussian designs, the noiseless terminal limit and a balanced low-noise regime for the noisy statements, and its authors state that correlated designs and finite imbalance remain to be treated ([[decleves2026statistical]], Section 5).

**Deep-network experiments.** [[lippl2024inductive]] uses ResNet-18 and Vision Transformer experiments on vision tasks, and [[anguita2026theory]] uses ResNet-18 vision experiments and Transformer experiments on modular arithmetic, to test whether the scales identified in the theory affect fine-tuning performance. [[anguita2026theory]] reports that smaller relative scaling in earlier layers, smaller absolute initialization scale and smaller readout reinitialization scale improve fine-tuning in its settings, and that the interventions produce representation signatures predicted for a pretraining-dependent rich regime ([[anguita2026theory]], Section 6). These are empirical tests of the proposed controls, not derivations of the selected interpolant in those architectures; the same paper notes that its analysis does not cover nonlinearities, residual connections or batch normalization, and leaves a more careful study of sparsity and overlap to future work ([[anguita2026theory]], Sections 6 and 7).

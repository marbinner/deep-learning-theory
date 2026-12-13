---
type: result
summary: On a two-layer linear CNN teacher-student model with Gaussian inputs, the authors report a large gap between a finite-channel convolutional network and its infinite-channel Gaussian-process limit and attribute it to feature learning.
rigor: empirical
provenance: published
source: "[[naveh2021self]]"
locator: "Section IV.3, IV.4, Figure 1; Section IV.1"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Langevin dynamics to equilibrium]]", "[[Squared loss]]"]
unreported: [target, initialization, regime]
supports: ["[[Equivariance may explain why a finite convolutional network beats its infinite-channel limit]]"]
models: ["[[Teacher-student setup]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

In a teacher-student setup in which the teacher is a two-layer linear convolutional network with $C^\star$ channels whose convolutional windows do not overlap, and the inputs are isotropic Gaussian, the authors report that a student CNN of a finite number of channels $C$ shows "a large performance gap [...] over the infinite-$C$ (GP) limit" (Section IV.4); the gap is their observation, and the paper attaches no figure and no number to it. Their self-consistent Gaussian process theory, whose shifted-target equation is solved numerically, predicts the agreement of the trained networks with the teacher — the cosine distance $\alpha$ of Figure 1 — well away from the Gaussian process limit, that is, for a small number of channels (Section IV.3). The Gaussian process of the student cannot show it: without pooling it "fails to take advantage of the weight sharing property of the underlying CNN" and coincides with the Gaussian process of a fully connected network, which is "quite inappropriate for the task" (Section IV.1). The authors attribute the gap to feature learning, "which is completely absent in GPs" (Section IV.4). The same paper shows numerically that the eigenvalues of the hidden-weight covariance of an ensemble of such networks follow a Marchenko–Pastur law plus a rank-one perturbation, with a sharp transition between a feature learning regime and a lazy one at a critical number of channels (Section IV.4, Eq. 18).

> [!notation]
> - $C$ — the number of channels of the student convolutional network; the source writes it `C`.
> - $C^\star$ — the number of channels of the teacher; the source writes it `C^*`.
> - $C_{\mathrm{crit}}$ — the critical number of channels below which the student is in the feature-learning regime, the transition of Eq. 18; the source writes it `C_{\rm{crit}}`.

```quote
Indeed GP is sub-optimal here, since it does not represent the CNN's weight sharing present in the teacher network. Weight sharing is intimately tied with feature learning in the first layer, since it aggregates the information coming from all convolutional windows to refine a single set of repeating convolution-filters. Empirically, we observed a large performance gap of finite $C$ CNNs over the infinite-$C$ (GP) limit, which was also observed previously in more realistic settings [23, 13, 34]. Taken together with the existence of a clear feature in the teacher, a natural explanation for this performance gap is that feature learning, which is completely absent in GPs, plays a major role in the behavior of finite $C$ CNNs.
```

## Method

The student is a two-layer linear CNN with one hidden layer of $C$ channels over non-overlapping convolutional windows of length $\mathrm{w}$ on an input of dimension $d = N\mathrm{w}$; the teacher is the same network with $C^\star = 1$ channel, and both are trained by the same rule. The inputs are i.i.d. standard Gaussian. The student is trained with full-batch gradient descent on the mean squared error loss (Eq. 2) plus weight decay and additive Gaussian noise of magnitude $\sigma$ (Eq. 1), and the outputs are averaged over the ensemble of the noise realizations and over the dynamics after the parameters reach equilibrium, so the statement is about the equilibrium of that dynamics. The agreement with the teacher is the cosine distance $\alpha$ between the ensemble-averaged prediction and the teacher, plotted against $C$ in Figure 1, at $n \in \{62, 200, 650\}$ training samples and $\mathrm{w} \in \{15, 30, 60\}$. The output weights of both networks are drawn from a centred Gaussian with a variance that shrinks with the width of the layer, the first-layer filters from a centred Gaussian of variance $\mathrm{v}/\mathrm{w}$ per entry, and the theory sets both variances to 1 for simplicity (Eq. 16), which makes the constant $\lambda$ of Eq. 13 equal to $1/(N\mathrm{w})$.

> [!notation]
> - $\mathrm{v}$ — the variance the source calls `sigma_a^2` for the output weights and `sigma_w^2` for the first-layer filters, set to 1 in the theory of Eq. 16.

> [!notation]
> - $\mathrm{w}$ — the stride and the length of one convolutional window of the toy model; the source writes it `S`, which the wiki reserves for the training sample.
> - $N$ — the number of non-overlapping convolutional windows of the input; the source writes it `N`.
> - $\alpha$ — the cosine distance between the ensemble-averaged prediction and the teacher, the quantity of Figure 1; the source writes it `\alpha`.

## Remarks

- This note bears on [[Equivariance may explain why a finite convolutional network beats its infinite-channel limit]] by joining the two together, and the joining is the wiki's, not the source's: the source does not mention that conjecture, nor CIFAR-10, nor a rectified linear activation, nor stochastic gradient descent. Each setting is its own paper's. The conjecture's source ([[novak2019bayesian]], Section 5.3, Table 1) measured a gap in test error on CIFAR-10 between a convolutional network with a rectified linear activation trained by stochastic gradient descent with a large learning rate and the Gaussian process of its infinite-channel limit, at the same depth and the same weight and bias variances. Here the gap is an observation of a linear two-layer teacher-student model on synthetic Gaussian data, whose channels are few, whose training rule is noisy gradient descent taken to equilibrium with weight decay, and whose feature-learning transition the source locates at a critical number of channels that Eq. 18 gives as a function of the window length, the sample size and the noise, and that the source evaluates at $C_{\mathrm{crit}} = 473$ for the setting of its Figure 2B.
- The mechanism the source gives is feature learning enabled by weight sharing, and it is the source's own explanation of the gap ("a natural explanation"), offered together with the observation. It does not say that the gap is due to translation equivariance; the weight sharing of this teacher acts on non-overlapping windows of a one-dimensional input, which is not the translation structure of an image.
- The theory is a saddle-point approximation to self-consistent equations over the cumulants of the network's output prior, verified numerically on this toy model; it is not a theorem, and the gap itself is the authors' observation, which they say was "also observed previously in more realistic settings".
- The parts of the setup the source fixes but the wiki holds no condition note for — the two-layer linear convolutional architecture of the teacher and the student, the weight decay, and the Gaussian initialization of the output weights and of the first-layer filters — are stated in the statement and the Method; the experiment's numbers belong to the statement and not to a condition. The loss is named in `assumes` as the [[Squared loss]], which is what Eq. 2 of the source is; the training rule is named there as [[Langevin dynamics to equilibrium]], whose own statement covers the noisy gradient descent with weight decay of Eq. 1 taken to equilibrium. The teacher-student shape is named in `models` through the [[Teacher-student setup (definition)|definition]], whose axis is the target and which this note therefore does not repeat under `assumes`; the architecture is named in `architectures`. What is left under `unreported` is the target beyond its shape, the initialization beyond its variances, and the regime: the source states none of the three as a condition, and its critical number of channels depends on all three.
- The source's symbols are `C` for the number of channels of the student, `C^*` for that of the teacher, `S` for the stride and length of the convolutional window — written $\mathrm{w}$ here, because the wiki reserves `S` for the training sample — `N` for the number of windows and `\alpha` for the cosine distance; this wiki quotes them as code and writes the ensemble agreement in words.

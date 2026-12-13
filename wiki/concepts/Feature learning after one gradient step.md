---
type: concept
summary: "A single large step on the first layer already adds a low-rank, task-relevant spike to random features."
home: "[[Feature learning]]"
prerequisites: ["[[Random features model]]", "[[Multi-index models]]"]
frameworks: ["[[Gaussian equivalence]]"]
models: ["[[Two-layer network]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> One gradient step on the first layer of a two-layer network, with a step size that grows with the sample size, is enough to add rank-one spikes to the feature matrix, and with a batch that reaches the dimension to the leap index of the target it turns the first-layer weights towards the target's leading degree-$q$ subspace; below that batch it learns none of it.

A [[random features model]] draws its first layer at random and never trains it, so its features are independent of the labels. The smallest departure from that model is a single gradient step on the first layer. It is small enough to be analysed exactly, in the proportional regime of high-dimensional statistics or with a batch that grows as a power of the dimension, and it shows how the features come to depend on the target, which is what a kernel method cannot do: the gradient of the first layer is a rank-one matrix built from the correlation of the labels with the inputs, so the step moves every weight by a multiple of that one direction, and the feature matrix acquires a component along the polynomial features of the target's direction. Three lines of work prove what this buys. [[moniri2023theory]] take a step size that grows as a power of the sample size and show that the feature matrix gains one spike per polynomial degree, with exact limits for the training and test errors. [[dandi2023how]] take a batch that grows as a power of the dimension and show that the step learns the subspace spanned by the leading singular vectors of the target's degree-$q$ component once that power reaches the target's leap index — a single direction when $q=1$, however large the batch — and none of it below. [[young2026onestep]] allow the inputs' covariance an anisotropic, possibly ill-conditioned bulk plus a rank-one spike, bound the degree and the rank of the correction the step adds by one threshold exponent, and show that at the exponent's boundary the step sits at the [[Maximal update parametrization]] scale. All three work in the [[two-layer network]] on Gaussian inputs, and [[moniri2023theory]] and [[dandi2023how]] train the second layer on data that the first layer did not see.

## Intuition

> [!notation]
> - $\beta$ — the empirical correlation of the labels with the inputs, $\beta = X^\top y / n$.
> - $q$ — the leap index of the target.
> - $g$ — the link function of the single-index target, a Hermite series with no decay condition on its coefficients.
> - $G$ — the negative gradient of the empirical risk at initialization.
> - $F$ — the trained feature matrix after the gradient step, the activations of the first layer on the second half of the samples.
> - $s$ — the number of polynomial degrees whose spikes appear. Here $s$ is a count of degrees, not the loss.

Write the gradient of the first layer at initialization. For the squared loss on $n$ samples it is, up to the factor of the output weights, the matrix that pairs the residual of each unit's output with the input, weighted entry by entry by the derivative of the activation at that unit's preactivation. It is an outer product of the labels with the inputs. The part of the labels that is uncorrelated with the inputs averages out, and what remains is the empirical correlation

$$\beta = \frac{1}{n} X^\top y,$$

which is a noisy estimate of the target's direction when the target is a [[single-index models|single-index model]]. The step therefore adds to the first layer a rank-one matrix, and the trained feature matrix is the initial one plus the image of that rank-one matrix under the activation.

The non-linearity spreads the one direction over the polynomial degrees. Expanding the activation in Hermite polynomials, the $k$-th term of the expansion turns the $k$-th power of the moved preactivation into the $k$-th power of the estimated direction, so the feature matrix gains a spike at each degree whose coefficient in the activation is non-zero. Which spikes are visible depends on the size of the step: the $k$-th spike has operator norm that grows with $\eta^k$ and exceeds the bulk of the feature matrix, of order $\sqrt{n}$, once the step is large enough, so a step that grows with $n$ makes the low degrees stand out, and the windows of the source's theorem say how many.

The batch decides something else, namely whether the estimated direction is the target's at all. The correlation $\beta$ is a noisy estimate of the target's direction: under [[moniri2023theory]]'s Conditions 2.1–2.4 its alignment with the target direction converges in probability to a constant set by the signal-to-noise ratio — the square of the target's first Hermite coefficient over that plus the noise variance times the ratio of the sample size to the dimension — so the alignment improves as the batch grows relative to the dimension (Section 3, equation 3). For a centered target whose first non-zero Hermite component is at degree $q$ the step needs a batch of the order of $d^q$, which is the content of the two theorems after the next one, and below that it learns nothing.

## The smallest model that shows it

Take standard Gaussian inputs in $d$ dimensions, a single-index target $f^\star(x) = g(u^\top x)$ with a direction $u$ of norm one, and a two-layer network of width $m$ with activation $\varphi$ and output weights frozen at initialization. Write $G$ for the negative gradient of the empirical squared loss at initialization and $\eta$ for the learning rate; this is the wiki's own normalisation, and the sources differ in how they scale it. One step at learning rate $\eta$ replaces the first-layer weights by $W_0 + \eta G$, and the feature matrix on a fresh batch $\tilde X$ becomes

$$F = \varphi\bigl(\tilde X W_0^\top + \eta\, \tilde X G^\top\bigr).$$

[[moniri2023theory]] writes the same update $W = W_0 + \eta G$ but with $G$ the *rescaled* negative gradient, the width times the derivative of the loss taken with a negative sign, and its outer weights initialised at the inverse square root of the width times a standard Gaussian vector (Section 2.2); [[young2026onestep]] instead keeps a weight-decay factor on the initial weights, the trained weights a shrinkage times the initial ones plus the step (Assumption 2). The gradient $G$ is, to leading order, a rank-one matrix: the outer product of the estimated direction $\beta$ with the vector of output weights, times the first Hermite coefficient of the activation. Expanding the activation in Hermite polynomials and keeping the powers of $\eta$ turns the trained feature matrix into the untrained one plus a sum with one term per degree $k$: the $k$-th term is the $k$-th power of the estimated direction, weighted by the $k$-th Hermite coefficient of the activation and by the $k$-th powers of the output weights. Each term is a rank-one matrix whose left singular vector is the $k$-th monomial feature of the estimated direction, so the spike at degree $k$ carries exactly the information about the target's $k$-th Hermite component. This is the calculation that [[One gradient step adds a spike per degree to the feature matrix]] makes rigorous, with the remainder controlled in operator norm.

The two scales of the problem now separate. The step size decides how many spikes rise above the bulk, and the batch decides whether $\beta$ points at $u$. The first is the content of the theorem in the next section; the second is the content of the two theorems after it, which put the threshold at the [[leap index]] of the target.

## Formal statement

The theorems speak about the trained weights, not about the size of the loss. Two of them bound one quantity: the squared fraction of a first-layer weight that lies in the target's index subspace.

![[Captured fraction of a weight]]

The definition that follows turns a positive value of that quantity into a property of the run, and it is the sense in which the page uses the phrase.

![[Non-vanishing captured fraction]]

The first theorem is the spectral one. It is stated in the proportional regime, where the sample size, the input dimension and the width grow together, and it covers a step size that grows as a power of the sample size: the feature matrix then equals the untrained one plus one spike per degree up to the number that the exponent of the step size allows, and the training and test errors of the ridge readout are characterized by those spikes.

![[One gradient step adds a spike per degree to the feature matrix]]

The second and third theorems are stated for a batch that grows as a power of the dimension, and they locate the threshold at which the step learns the leading subspace of the target's degree-$q$ component. The power is the [[leap index]] of the target: the degree of its first non-zero Hermite component, which is the [[Information exponent (definition)|information exponent]] when the target is single-index and has zero mean.

![[One gradient step learns a leap-index subspace when the batch reaches the dimension to the leap index]]

![[One gradient step learns no target direction below a batch of the dimension to the leap index]]

The two pairs are not two versions of one theorem. The first is about the spectrum of the feature matrix and the errors of the readout, in a regime where the batch is proportional to the dimension and the step size carries the scaling. The second is about the weights themselves, in a regime where the batch is a power of the dimension set by the target, and it says nothing about the loss.

The third line of work states the same spectral result for spiked, anisotropic inputs, and it is the one that carries the comparison with the first. It allows the inputs' covariance a bounded, possibly anisotropic and ill-conditioned bulk plus a rank-one spike of strength $n^{\nu}$, both network scalings, weight decay, and no target model at all: the loss and the labels enter only through the size of the training residuals. One threshold exponent combines the network scaling, the step size and the spike strength, and bounds both the degree the correction keeps and its rank.

![[One gradient step on spiked inputs adds a polynomial hierarchy of bounded rank to the feature matrix]]

Its boundary is where the change of the preactivations stops being negligible. At the step size where the threshold exponent vanishes, in an isotropic mean-field example whose labels are the spike coordinate, the preactivations change by an order-one amount along the spike: this is the [[Maximal update parametrization]] scale, which the exponent's sign separates from both the negligible regime above it and the divergent one below.

![[One gradient step at the critical step-size scale of a spiked input changes the preactivations by an order-one amount along the spike]]

And the comparison with the first theorem cuts both ways. The source matches its degree cutoffs to the step-size windows of [[moniri2023theory]] under the identification of their learning-rate exponent with its threshold exponent, and its variance-matched correction keeps the constant variance-shift term that the ordinary-power expansion of that theorem omits: in an example it constructs that is isotropic and unspiked, in the quadratic window of that theorem's step sizes, the ordinary-power approximation itself has an error that diverges at the $\sqrt{n}$ scale, because keeping only ordinary powers omits the variance shift of the bulk-gradient remainder. What fails is the ordinary-power form of that theorem's correction in its own isotropic, unspiked setting; what survives of the comparison is the correspondence of the degree cutoffs with the step-size windows.

![[The ordinary-power feature expansion of one gradient step omits the variance shift of the bulk-gradient remainder and its error diverges]]

## Evidence and limits

Both sources test their theorems by simulation. [[moniri2023theory]] use a shifted ReLU activation with $n = 1000$, $m = 500$, $d = 300$ and a penalty of $0.01$, and report the spectrum of the feature matrix after a step of size $\eta = n^{0.29}$: two isolated spikes appear, with the top two left singular vectors aligned with the linear and the quadratic features of the estimated direction (Section 5, Figure 2). They then compare two targets, one with a quadratic component and one without, and find that the training and test errors of the two separate in the window of exponents where the quadratic spike appears and not before (Figure 3). [[dandi2023how]] report the cosine similarity between the gradient and the target directions for a two-index target and find a single learned direction at leap index one and all directions learned once the batch reaches the corresponding power of the dimension (Figure 4), and they show a target whose nonlinear part does not depend on the learned direction, for which the step does not improve the generalization error over the random features (Figure 3).

The limits are the assumptions of the two settings, and they are narrow in the same places. The inputs are Gaussian and isotropic, so all the structure is in the target; the network has two layers and only the first is trained by the step; and the second layer is fitted on data that the first layer did not see, either the other half of a split sample or a fresh batch. Both sources use sample splitting and leave the same-data case open: [[moniri2023theory]] note that their two-step procedure does not cover the case where feature learning and ridge regression use the same data, and leave it as a future direction (Section 6), and [[dandi2023how]] assume resampling for convenience and expect their picture to hold without it at a slightly worse sample complexity, which they do not prove (Section 3.2).

There are limits inside the theorems too. [[moniri2023theory]] state their result for a step size in the windows $((s-1)/(2s), s/(2s+2))$, where $s$ is the number of spikes, and leave the boundary case and the exponent $1/2$, where the number of spikes diverges, open (Section 6); if the target has no linear Hermite component, the step does not change the limiting loss (Section 4.2). [[dandi2023how]] prove the negative side for a batch below $d^q$ and the positive side at $d^q$, but the positive side only recovers the subspace spanned by the leading singular vectors of the target's degree-$q$ component, which can be a strict subspace of the target's directions (Section 3.3). What the learned features do for the loss is a separate question: in the proportional regime, when the target's first Hermite component is non-zero, the source's informal Theorem 10 (full statement in Appendix C.2, under its Assumption 6 on the second-layer minimizer) states that the training and generalization errors of one step equal those of the conditional Gaussian features, which map to a linear model in the subspace orthogonal to the learned direction, so the part of the target orthogonal to the learned direction is still learned no better than by a kernel method (Theorem 10 and Corollary 11), and the matching upper bound is a conjecture (Conjecture 3.5). [[young2026onestep]] state its $o(\sqrt{n})$ operator-norm approximation for the fixed-degree Hermite truncation of the activation; the extension to the full, untruncated feature matrix needs power-law decay of the bulk spectrum and smoothness of the activation (Section 4, Corollary 12), and is open for general bulk spectra.

The third source tests its predictions numerically too. It verifies the divergence of the ordinary-power approximation error in its example for the full untruncated activation, with the variance-matched proxy shrinking in the same example (Section 3.4, Figure 2); on synthetic Gaussian data with a power-law bulk and a noisy single-index teacher it compares the proxy's singular values with the trained features (Section 5, Figure 3); and on balanced MNIST and Fashion-MNIST tasks and in deeper networks it finds that one update concentrates the first-layer change in a small singular subspace that captures most of the empirical label direction (Section 5, Figure 4 and Appendix F.5). It also separates what the step adds from what the input spike already carries at initialization (Corollaries 9 and 10 and Section 3.5): before training the spike contributes pure powers up to its own degree cutoff, and for a bounded spike only a linear term, so all quadratic and higher features come from the step.

## Relation to other ideas

The step sits between the two regimes that the [[lazy and rich regimes]] page separates. With a constant step size the spike carries only the linear component of a single-index target, so learning its non-linear components is impossible ([[moniri2023theory]], abstract and Section 1; there the source attributes the constant-step case to earlier work, [BES+22]); this is the same linear picture that a random features model has, in which the untrained first layer learns only the linear component of the teacher and the rest behaves as Gaussian noise (the [[Gaussian equivalence]] property, Section 1), though the source states that equivalence for the random features model and not for the one-step model. The growing step sizes of the theorems above are what leave that picture after a single update, without any of the machinery of a training trajectory.

The batch threshold has a counterpart in the sample complexity of [[One-pass SGD]]. The source contrasts the two costs for a single-index target of leap index $q$: one step needs a batch of order $d^{q}$, which is worse in samples than one-pass SGD, which needs $O(d^{q-1})$, and than a smoothed SGD, which needs $O(d^{q/2})$ ([[dandi2023how]], Section 2.1). But the step is one average of independent terms and so is parallel, with a time complexity of order $d + \log n$ (Section 2.1), while the sequential algorithms need $O(d)$ operations per step.

Finally, one step is the first term of a longer story. [[dandi2023how]] prove, for polynomial activations and targets of its Assumption 3, that further steps with a batch of order $d$ add the directions that are linearly connected to those already learned, which is the [[staircase property]] of the target. The one-step results are what make the beginning of that trajectory exact.

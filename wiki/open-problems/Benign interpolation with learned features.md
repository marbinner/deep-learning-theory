---
type: open-problem
summary: "Which properties of the evolving feature covariance let a network fit independent label noise while its excess risk tends to zero?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> For a training sample with independent label noise, when does a network trained by gradient descent interpolate the noisy labels with a learned first-layer feature, and what condition on the data and on the training rule decides whether its test risk tends to zero?

## The question

No paper states this question as a single conjecture, so the page states no conjecture of its own: what is missing is a precise statement of which networks, under which training rule and on which data model, interpolate independent label noise with a feature learned by the first layer while the test risk stays at the noise floor. The results below answer it in single settings — a two-layer convolutional network on two-patch data, a two-layer ReLU network on XOR clusters, two steps on single-head attention, a deep network in the lazy regime — but no source assembles them into a statement of what the learned feature itself has to satisfy.

What the results agree on is that the trained feature aligns with the signal directions of the data and does not align with the noise directions of the training sample, and that the test risk is then the noise floor plus a term that vanishes with the training time or the sample size: the two-layer convolutional source reads this off the coefficients of its signal-noise decomposition ([[A two-layer convolutional network has benign overfitting above a signal-to-noise threshold]]), the XOR source off the alignment of the neurons with the core features ([[A two-layer ReLU network on XOR cluster data groks to benign overfitting]]), and the attention source off the softmax weight of the signal token ([[Two gradient steps on single-head attention interpolate benignly above a signal-to-noise threshold]]). The question is when this alignment happens, what data and training conditions decide it, and whether the picture carries from a two-layer network on a synthetic target to a deeper one on data whose features are not written down by hand. The companion page [[Feature learning in deep non-linear networks]] asks the feature-learning part on its own, without the label noise.

## What is known

What is known is a set of exact results, each in one setting, each placing the test risk of a trained network on data with independent label noise. They are listed below by the setting in which each holds; the page's table groups them by model system and architecture.

On two-patch data — one patch a signed signal direction and one a Gaussian noise patch — a two-layer convolutional network with a fixed second layer, trained by full-batch gradient descent from a Gaussian initialization, interpolates the noisy labels with test loss at most $6\varepsilon + \exp(-n^2)$ when $n\,\mathrm{SNR}^q = \tilde\Omega(1)$, up to a polylogarithmic factor in $\varepsilon^{-1}$:

![[A two-layer convolutional network has benign overfitting above a signal-to-noise threshold]]

Below the same threshold, the same network and the same training memorize the noise and its test loss is of constant order:

![[A two-layer convolutional network memorizes noise below a signal-to-noise threshold]]

The two together are a phase transition between benign and harmful overfitting, with the two theorems' conditions leaving a band between them that the source does not characterize.

On XOR cluster data — two orthogonal means, each label carrying a mixture of two Gaussians, with a constant fraction of the labels flipped — a two-layer ReLU network of width $m$ with a fixed random second layer, trained by full-batch gradient descent on the logistic loss, fits the whole training set for $1 \le t \le \sqrt n$ steps and, for $Cn^{0.01} \le t \le \sqrt n$, reaches exponentially small test error while still fitting it:

![[A two-layer ReLU network on XOR cluster data groks to benign overfitting]]

The benign overfitting is reached by [[Grokking|grokking]]: the test error is near-random at the first step and falls to exponentially small while the training error is still zero.

On two-token data with flipped labels, the two results below are about two interpolation rules on the same model: two steps of full-batch gradient descent from zero interpolate benignly, and the maximum-margin rule does not below the threshold. Writing $\rho$ for the common norm of the two signal directions, two steps of full-batch gradient descent from zero on a single-head attention model interpolate and generalize when the ratio $\rho/\sqrt d$ is at least the inverse square root of the sample size:

> [!notation]
> - $\rho$ — the common norm of the two signal directions of the single-head attention data model below; the source of [[magen2025benign]] writes it in bold-free text as `\rho`.

![[Two gradient steps on single-head attention interpolate benignly above a signal-to-noise threshold]]

The maximum-margin interpolator of the same model on the same data, below the same threshold, has test error at least one sixteenth:

![[The maximum-margin interpolator of single-head attention overfits harmfully below a signal-to-noise threshold]]

And on a mixture of strongly log-concave clusters with flipped labels, a deep ReLU network trained in the lazy regime on the logistic loss, with a step size of order $L^{-2}(\log m)^{-5/2}$ and within a ball of radius $O(L^{-9/2}(\log m)^{-3})$ of the initialization, has test error at most the flip rate plus a term that falls with the number of training samples over the Lipschitz constant of the trained network:

![[A deep ReLU network in the lazy regime reaches the Bayes test error on a noisy mixture]]

This last result is proved under the lazy regime, whose parameters stay within a ball of radius $\omega$ around the initialization: the bound is on the network the algorithm outputs at its stopping time, and its test error is at the flip rate.

## What a solution would have to show

A solution would have to say, for a training rule and a data model with independent label noise, when the interpolated network generalizes at the noise floor, and to prove that the criterion is decided by the feature the first layer learns: its alignment with the signal directions of the data and its orthogonality to the noise directions of the sample. Concretely it would have to reach three things the results above do not:

- a statement that holds for a network of depth greater than two, where the trained feature has to survive across layers rather than in the first step of one layer;
- a criterion stated on the learned feature or on the data, not a list of inequalities on the dimension, the width, the step size and the signal-to-noise ratio that each proof writes for its own setting;
- data whose signal feature is not written down as a two-patch or two-token construction, or an argument for why the synthetic separations carry to data that is not hand-written.

What the results above leave out is exactly these three. They prove benignity for one architecture and one data model at a time, under conditions that name the constants of that proof, and the lazy-regime result reaches the noise floor with the parameters kept near their initialization. A solution that only extended them to a second two-layer target would not answer the question.

## Approaches tried

The approaches below each prove a benign- or harmful-interpolation result in one setting and stop at the boundary of that setting.

**A signal-to-noise threshold for a two-layer convolutional network** ([[cao2022benign]]) tracks the coefficients of the decomposition of the filters of a two-layer convolutional network into the initialization, the signal direction and the noise directions through gradient descent, and shows that one threshold in the signal-to-noise ratio decides the outcome: above it a filter learns the signal and no filter memorizes the noise ([[A two-layer convolutional network has benign overfitting above a signal-to-noise threshold]], its Theorem 4.3), and below it the network memorizes the noise and its test loss is of constant order ([[A two-layer convolutional network memorizes noise below a signal-to-noise threshold]], its Theorem 4.4). It went as far as a phase transition between benign and harmful overfitting, proved outside the neural tangent kernel regime. It stops at two layers and at the two-patch data model, and its conditions name the dimension, the sample size, the width, the step size and the initialization scale of that one proof.

**A feature-learning proof of grokking** ([[xu2024benign]]) proves that a two-layer ReLU network with a fixed random second layer, trained on XOR cluster data with flipped labels, fits the whole training set for $1 \le t \le \sqrt n$ steps and then reaches exponentially small test error while still fitting it for $Cn^{0.01} \le t \le \sqrt n$ ([[A two-layer ReLU network on XOR cluster data groks to benign overfitting]], its Theorem 3.1), by tracking the ratio of the sigmoid losses of the samples. It went as far as a benign-overfitting guarantee reached by [[Grokking|grokking]], on a non-linear data distribution, for the first time. It stops at two layers, at the synthetic XOR cluster data, and at an upper bound on the number of iterations: the proof holds the loss ratio near one only up to $t = \sqrt n$ steps.

**The interpolating rule and the threshold** ([[magen2025benign]]) proves two interpolation results on the same single-head attention model with two-token data and flipped labels: two steps of full-batch gradient descent from zero interpolate benignly above the signal-to-noise threshold $\rho/\sqrt d = \Omega(1/\sqrt n)$ ([[Two gradient steps on single-head attention interpolate benignly above a signal-to-noise threshold]], its Theorem 5), while the maximum-margin interpolator has test error at least one sixteenth below it ([[The maximum-margin interpolator of single-head attention overfits harmfully below a signal-to-noise threshold]], its Theorem 12), which makes the threshold tight for the maximum-margin rule. It went as far as a tight threshold in one model, proved for two rules. It stops at a two-token data model, at the attention model of the source, and at two steps of training; the analysis of the max-margin rule is for the solution of the maximum-margin problem (4.1) of that model.

**The lazy regime and the Lipschitz constant** ([[zhu2023benign]]) proves that a deep ReLU network trained in the lazy regime on a mixture of strongly log-concave clusters with flipped labels has test error at most the flip rate plus a term that falls with the number of training samples over the Lipschitz constant of the trained network ([[A deep ReLU network in the lazy regime reaches the Bayes test error on a noisy mixture]], its Theorem 1). It went as far as a benign-overfitting bound for a deep network and the reading that interpolating a smoother function gives a faster rate. It stops at the lazy regime, and its separation condition is checked empirically rather than proved.

None of these reaches a deeper network with a learned feature, a criterion stated on the learned feature, or data that is not synthetic; together they map the frontier that the question asks to go beyond.
---
type: paper
title: "Benign Overfitting in Single-Head Attention"
authors: [Roey Magen, Shuning Shang, Zhiwei Xu, Spencer Frei, Wei Hu, Gal Vardi]
year: 2025
venue: "Advances in Neural Information Processing Systems 38 (NeurIPS 2025)"
arxiv: "2410.07746"
doi: 10.52202/085713-4231
summary: Proves that a single-head softmax attention model on token data fits label-flipped training data and still generalizes after two steps of gradient descent above a signal-to-noise threshold, and overfits harmfully below it.
review: draft
---

## What it shows

- Studies a single-head softmax attention model $f(X;v,a) = v^\top X^\top \mathbb{S}(Xa)$ on inputs of $T$ tokens in $\mathbb{R}^d$, trained on the logistic loss, from zero initialization (Sections 2.2 and 3).
- On the data distribution of its Definitions 1 and 2: one token of each sample is the signal $\mu_1$ or $\mu_2$, the other tokens are Gaussian and orthogonal to the signal of the other class, and a constant fraction $\eta$ of the labels is flipped; the signal-to-noise ratio is $\rho/\sqrt d$ with $\rho = \lVert\mu\rVert$.
- Proves that under Assumption 3, which fixes $d \ge \mathrm{C}n^2\log(n/\delta)/\eta^2$, $\rho = \mathrm{c}_\rho\sqrt{d/n}$, a constant number of tokens, a step size of order $n/d$ and zero initialization, after two iterations of gradient descent the classifier is correct on every training point, its test error is at most $\eta+\exp(-\sqrt n/2)+\exp(-\mathrm{C}_1\eta d/(\mathrm{c}_\rho^{0.1}n^{1.5}))$, and the softmax weight of the signal token is bounded below on the clean samples while the weight of the noise tokens is bounded below on the flipped ones (Theorem 5, with Remark 6 sharpening the first bound when $\mathrm{c}_\rho$ is constant).
- Proves two further results for two rules that return a maximum-margin interpolator: a test-error bound under Assumption 7 with $\mathrm{SNR} = \Omega(1/\sqrt n)$ (Theorem 8), and the same for a minimum-norm interpolator with a margin at least $\gamma_0$, for some $\gamma_0$ (Theorem 10); and a lower bound of $1/16$ on the test error of the maximum-margin interpolator on two-token data when $\rho \le \sqrt{d/(\mathrm{C}n)}$ (Theorem 12), which makes the $\Omega(1/\sqrt n)$ threshold tight for that rule.
- Reports experiments that benign overfitting appears after two iterations for $n=200$, $d=40000$, $T=2$ and a step size of $0.025$ and signal $\rho=30$ (Section 6, Figure 1), that a smaller step size moves it to about $150$ iterations (Appendix A.4, Figure 3), and a heatmap of the test accuracy across signal-to-noise ratios and sample sizes against the curve $\mathrm{SNR}^2 = 2.1/n$ for $d=900$, $T=5$ and a step size of $0.015$ (Section 6, Figure 2).

> [!notation]
> - $v$ — the head of the attention model, the vector that the output of the attention layer is read with. The source writes it in bold as `\bm{v}`.
> - $a$ — the direction that the attention logits are computed with, in place of the key-query matrix: the source writes `\bm{p}`, which this wiki reserves for the number of trainable parameters, so this note writes it $a$.
> - $T$ — the number of tokens of one input. The source writes it upright as `\mathrm{T}` and in bold-free text as `T`.
> - $\mu$ — the signal direction of one class, with $\lVert\mu_1\rVert = \lVert\mu_2\rVert = \rho$. The source writes it in bold as `\bm{\mu}_{1},\bm{\mu}_{2}`.
> - $\rho$ — the common norm of the two signal directions, so that the signal-to-noise ratio is $\rho/\sqrt d$. The source writes it in bold-free text as `\rho`.
> - $\mathrm{SNR}$ — the signal-to-noise ratio $\rho/\sqrt d$. The source writes it upright as `\mathrm{SNR}`.
> - $\mathrm{C}$ — a sufficiently large constant, which may depend on the constants $\mathrm{c}_\rho$ and $\mathrm{c}_T$ of the assumptions. The source writes it as `C`.
> - $\mathrm{c}$ — the constants of the assumptions, with a subscript naming which one: $\mathrm{c}_\rho$ sets the signal strength, $\rho = \mathrm{c}_\rho\sqrt{d/n}$, and $\mathrm{c}_T$ bounds the number of tokens, $T \le \mathrm{c}_T$. The source writes them `c_{\rho}` and `c_{T}`.
> - $\gamma$ — the margin that the minimum-norm interpolator keeps on every training point; the source writes it `\gamma`. Theorem 10 holds for margins at least a threshold $\gamma_0$ that it asserts exists.
> - $\delta$ — the probability of failure of the statement. The source writes it in bold as `\bm{\delta}` in one place and as `\delta` elsewhere.

## Limits

The model is one attention layer with a fixed query direction, two to a constant number of tokens, trained from zero initialization on the logistic loss; the gradient descent result is stated for two steps, and the paper's conclusion asks for more steps without norm minimization, for more complex data distributions and for deep attention. The maximum-margin results are for a rule that is not gradient descent, though the paper reports weight-decay experiments that encourage it. The tight threshold is proved for the maximum-margin rule on two tokens; for gradient descent the paper proves benign overfitting above $\Omega(1/\sqrt n)$, with no matching lower bound for gradient descent.
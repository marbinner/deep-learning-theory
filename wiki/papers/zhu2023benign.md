---
type: paper
title: "Benign Overfitting in Deep Neural Networks under Lazy Training"
authors: [Zhenyu Zhu, Fanghui Liu, Grigorios G. Chrysos, Francesco Locatello, Volkan Cevher]
year: 2023
venue: "International Conference on Machine Learning (ICML) 2023, PMLR 202:43105-43128"
arxiv: "2305.19377"
summary: Bounds the test error of a deep ReLU network trained in the lazy regime on a mixture with flipped labels by the label-noise rate plus a term that falls with the normalized margin over the Lipschitz constant.
review: draft
---

## What it shows

- Studies a depth-$L$ fully connected ReLU network with scalar output and NTK initialization, trained on the logistic loss by SGD, one sample drawn at each step (Algorithm 1), of step size $\alpha \gtrsim L^{-2}(\log m)^{-5/2}$ within a ball of radius $\omega$ around the initialization (Sections 2 and 3).
- On the mixture data model of Section 3.1 — a clean label, a strongly log-concave cluster component $z$ plus $\tilde y \mu$, and labels flipped with a rate the note writes $\nu$ — and under the assumptions that the inputs are bounded and that the neural tangent kernel is larger in expectation on pairs of the same class than on pairs of different classes (Assumptions 1 and 2), it proves that the network $f(x; W^{(n)})$ that its Algorithm 1 outputs has test error at most $\nu + \exp(-s\,\mathcal{K}((n\alpha(1-2\nu)C_{\mathrm{N}}/\mathrm{Lip}_f)^2))$ (Theorem 1), where $s$ is the strength of the log-concavity, $\mathcal{K}$ the source's order of growth, and the probability is over the joint distribution of the inputs and the labels; the step size is $\alpha \gtrsim L^{-2}(\log m)^{-5/2}$ and the radius of the ball is $\omega \le O(L^{-9/2}(\log m)^{-3})$.
- Reads the bound as benign overfitting: the network fits the noisy training labels and its test error tends to the noise rate, with the rate of the second term set by the Lipschitz constant of the trained network, so that interpolating a smoother function gives a faster convergence rate (Section 3.3).
- Verifies Assumption 2 empirically on MNIST (Section 3.2, Figure 1).

> [!notation]
> - $z$ — the cluster component of an input: the part of the input that carries the class, sampled from the cluster distribution. The source writes it in bold as `\bm{z}`.
> - $\mu$ — the direction of the cluster means, the vector that the class enters the cluster component along. The source writes it in bold as `\bm{\mu}`.
> - $\tilde y$ — the clean label, before the flip. The source writes it as `\widetilde{y}`.
> - $\nu$ — the label-flip rate: the source writes it `\eta`, which this wiki reserves for the learning rate, so this note writes the flip rate $\nu$.
> - $\alpha$ — the step size of the gradient descent.
> - $\omega$ — the radius of the ball around the initialization that the parameters stay in; $\omega \le O(L^{-9/2}(\log m)^{-3})$ in Theorem 1.
> - $s$ — the strength of the log-concavity of the cluster distribution: the source writes it `\lambda`, which this wiki reserves for the strength of a penalty, so this note writes it $s$.
> - $\mathcal{K}$ — the order of growth that the source writes as $\Theta$: $\mathcal{K}(n)$ stands for a quantity between two positive constants times $n$. The wiki's $\Theta$ is the neural tangent kernel, so the note writes the order of growth this way.
> - $\mathrm{Lip}_f$ — the Lipschitz constant of the trained network $f$.
> - $C_{\mathrm{N}}$ — the kernel separation of Assumption 2: the gap in expectation of the neural tangent kernel between pairs of the same class and pairs of different classes; the source writes it `C_{N}`.

## Limits

The setting is the lazy regime: the analysis keeps the parameters within a ball of radius $\omega = O(L^{-9/2}(\log m)^{-3})$ of the initialization, so the network stays near its linearization and the feature map is the one at initialization. The separation of the classes enters through Assumption 2 on the neural tangent kernel, which the source checks on MNIST rather than proves in general, and the data model of Section 3.1 takes the cluster component to be a product of strongly log-concave marginals. The bound is on the test error of the trained network at a stopping time, not on every interpolator, and the paper's own framing is the extension of a two-layer result to depth, not a characterization of when features are learned.
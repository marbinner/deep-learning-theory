---
type: assumption
summary: "Change the hidden biases as a function of the initial sample gradient while keeping the four-unit network's initial predictions zero."
axis: initialization
assumes: ["[[Noisy three-bit parity]]", "[[Rectifiers initialized at four positive parity vertices]]", "[[Squared loss]]", "[[Gradient descent (definition)]]", "[[Fixed finite width]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Sparse parity]]", "[[Saddle-to-saddle dynamics]]"]
review: draft
---

Use the data and architecture of [[Noisy three-bit parity]] and [[Rectifiers initialized at four positive parity vertices]]. Use the same $n$ training examples for initialization and for [[Gradient descent (definition)|gradient descent]] with step $\eta=4$ on half the mean [[Squared loss|squared loss]]. All parameters are trainable. The readout starts at zero.

At the zero-bias reference point compute the negative sample gradient $\hat u$ of the readout, with entries

$$\hat u_j=\frac{1}{2n}\sum_{i=1}^n y_i\max(0,z_j(x_i)).$$

Write $\hat u_\parallel$ for the constant vector with all entries equal to the mean of the four coordinates, and $\hat u_\perp=\hat u-\hat u_\parallel$. Set the hidden bias vector $b$ once, before the first update, by one of the following choices.

| Choice | Initial bias vector |
| --- | --- |
| Zero | $0$ |
| Suppress the contrasts | $16\hat u_\perp$ |
| Reinforce the contrasts | $-16\hat u_\perp$ |
| Cancel to first order | $16\hat u$ |
| Cancel exactly when possible | $b_j=-\hat u_j/\hat D_{jj}$ |

Write $\mathbf 1$ for the indicator of a condition. Here $\hat D$ is diagonal, with $\hat D_{jj}=(2n)^{-1}\sum_i y_i\,\mathbf 1\{z_j(x_i)>0\}$. The last choice is used only if all denominators are nonzero and all eight vertices keep their strict activation signs in every unit. Otherwise record the construction as unavailable.

> [!notation]
> - $z_j(x)$ — scaled input to unit $j$ before adding its bias.
> - $\hat u$, $\hat u_\perp$ — initial negative gradient in the readout and its part perpendicular to the all-ones vector.
> - $\hat u_\parallel$ — constant component of the initial negative readout gradient.
> - $\hat D$ — diagonal of scaled sample correlations between labels and activation derivatives.

## Remarks

The two contrast interventions have the same norm. Every choice gives the same initial function. They use the labeled training sample to change how the network starts moving. The number 16 uses knowledge of the specified target law.

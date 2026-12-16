---
type: result
summary: In a tied-weight autoencoder with at least as many neurons as features, an l1 penalty or hidden-layer noise can produce polysemantic neurons even though a monosemantic solution exists.
rigor: empirical
provenance: published
source: "[[lecomte2023causes]]"
locator: "Sections 2.1-2.5, 3 and 4"
assumes: ["[[Standard basis vectors as autoencoder data]]", "[[Shallow tied-weight autoencoder with ReLU output and no biases]]", "[[Squared reconstruction error with an l1 penalty on the hidden activations]]", "[[Squared reconstruction error with symmetric hidden-layer noise and no l1 penalty]]", "[[Gaussian initialization scaled by the inverse square root of the width]]", "[[At least as many hidden units as features]]"]
unreported: [algorithm]
shows: ["[[Polysemanticity]]"]
about: ["[[Superposition]]", "[[Polysemanticity]]"]
review: draft
---

Consider a shallow autoencoder with $N$ features, $m \ge N$ hidden units, tied weights $A \in \mathbb{R}^{N \times m}$, no biases, a ReLU on the output, and the $N$ standard basis vectors as data, so that the output is $\varphi(AA^\top x)$ with $\varphi$ the ReLU activation. A monosemantic solution exists: each feature can have a hidden unit of its own.

The paper shows that an $\ell_1$ penalty on the hidden activations, with strength $\lambda$, produces a winner-take-all dynamic. By chance, the largest coordinates of some encodings share a hidden unit (the paper notes these need not be the largest weights at initialization); when those coordinates have opposite signs they form a benign collision, and training then strengthens the overlap. The predicted number of polysemantic neurons is about $N^2/(4m)$, and experiments with $N = 256$ and $m$ from 256 to 4096 follow this trend. With the $\ell_1$ penalty removed, symmetric hidden-layer noise with negative excess kurtosis pushes the encodings towards sparsity through an implicit regularization-like term; the paper's analysis assumes the encodings are fully learned, have unit norm, no interference, and sufficiently negative pairwise dot products. Experiments with bipolar noise show sparsity, and one example under bipolar noise (Figure 6) shows polysemanticity.

```quote
$m\geq n$ to make it clear that polysemanticity is not necessary in this setting.
[...]
the $i^{\mathrm{th}}$ hidden neuron represents the $i^{\mathrm{th}}$ feature, and there is no polysemanticity.
[...]
coordinates in encodings $W_{i}$ and $W_{j}$ get into a benign collision. This happens with probability $$\underbrace{\frac{1}{m}}_{\text{largest weight in $W_{i}$ is also largest in $W_{j}$}}\times\underbrace{\frac{1}{2}}_{\text{they have opposite signs}}=\frac{1}{2m},$$ so we should expect roughly $$\binom{n}{2}\times\frac{1}{2m}\sim\frac{n^{2}}{4m}$$ polysemantic neurons by the end.
[...]
on $n\approx 256$ and $m$ ranging from $256$ to $4096$ shows that this trend of $\Theta\left(\frac{n^{2}}{m}\right)$ does hold, and the constant $\frac{1}{4}$ seems to be fairly accurate as well.
[...]
the loss no longer contains the $l_{1}$ regularization term $\lambda\sum_{i}\mathopen{}\left\lVert W_{i}\vphantom{f}\right\rVert_{1}$;
[...]
Throughout, we will assume that the noise distribution $\mathcal{D}$ is symmetric around $0$, has variance $\sigma^{2}$, and fourth central moment $\mu_{4}$.
[...]
after $t$ steps of training, the representations are fully learned and there is no interference. More precisely, each encoding $W_{i}$ has norm $\mathopen{}\left\lVert W_{i}\vphantom{f}\right\rVert_{2}=1$; dot product $W_{i}\cdot W_{i^{\prime}}$ between pairs of different encodings ($i\neq i^{\prime}$) is sufficiently negative
[...]
Eliminating the rotationally symmetric part, we obtain the implicit regularization-like term $16\eta^{2}\sigma^{4}\mathopen{}\left\lVert W_{i}\vphantom{f}\right\rVert_{4}^{4}\mathopen{}\left(\frac{\mu_{4}}{\sigma^{4}}-3\right)$,
[...]
This means that when $\mathcal{D}$ has negative excess kurtosis, this part of the loss will incentivize $W_{i}$ to maximize its fourth norm $\mathopen{}\left\lVert W_{i}\vphantom{f}\right\rVert_{4}$, which under the constraint that $\mathopen{}\left\lVert W_{i}\vphantom{f}\right\rVert_{2}=1$ means pushing towards sparsity: indeed,
[...]
Figure 6: Sparsification process for a specific instance at $\sigma=0.01$ of bipolar noise.
[...]
the second encoding row $W_{2}$ has significant weights in the $7$ coordinates that were chosen by the other encodings
```

> [!notation]
> - $A$ — the tied encoder and decoder weight matrix of the auxiliary autoencoder.
> - $N$ — the number of features.

## Method

The weights are initialized as independent normal random variables with mean zero and standard deviation of order $1/\sqrt{m}$, and the penalty strength satisfies $\lambda \le 1/\sqrt{m}$ so that training does not kill all weights immediately. The paper trains the autoencoder and counts neurons that represent more than one feature; the experiment varies $m$ from $256$ to $4096$ with $N \approx 256$ features (Figure 3 and Section 2.5). For the noise experiment it varies the noise distribution and magnitude and measures the fourth norm of the encodings as a proxy for sparsity.

## Remarks

The paper calls this *incidental polysemanticity* and presents it as a second, non-mutually exclusive origin story of polysemanticity. It does not measure how much of the polysemanticity in large trained networks is incidental rather than caused by a shortage of neurons. The paper writes the training dynamics as gradient flow in Section 2.3 and as gradient descent with step size $\eta$ in Section 3.2 and Appendix C, but does not report the optimizer, learning rate or number of steps of its experiments.

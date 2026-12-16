---
type: result
summary: "In the additive Gaussian noise model the squared norm of the degree-D low-degree likelihood ratio is the expectation over two independent signal draws of the degree-D truncation of the exponential of their inner product."
rigor: proved
kind: theorem
provenance: published
source: "[[kunisky2020notes]]"
locator: "Theorem 2.6"
assumes: ["[[Additive Gaussian noise model]]"]
uses: ["[[Low-degree likelihood ratio]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
shows: []
quantity: []
models: []
architectures: []
review: draft
---

Under the [[Additive Gaussian noise model]] with prior $\mathcal{P}$ and a fixed degree $D$, the [[Low-degree likelihood ratio|degree-$D$ low-degree likelihood ratio]] satisfies

$$\lVert\Lambda^{\le D}\rVert_{L^2(\nu)}^2=\mathbb{E}_{\Xi^1,\Xi^2\sim\mathcal{P}}\left[\sum_{j=0}^{D}\frac{1}{j!}\langle\Xi^1,\Xi^2\rangle^j\right],$$

where $\Xi^1$ and $\Xi^2$ are drawn independently from $\mathcal{P}$.

```quote
#### Theorem 2.6 .

Suppose $\underline{\smash{\mathbb{P}}}$ and $\underline{\smash{\mathbb{Q}}}$ are as defined in Definition 2.1, with a sequence of prior distributions $(\mathcal{P}_{n})_{n\in\mathbb{N}}$.
Let $L_{n}^{\leq D}$ be as in Definition 1.14.
Then,

$$\|L_{n}^{\leq D}\|^{2}=\mathop{\mathbb{E}}_{\bm{X}^{1},\bm{X}^{2}\sim\mathcal{P}_{n}}\left[\sum_{d=0}^{D}\frac{1}{d!}\langle\bm{X}^{1},\bm{X}^{2}\rangle^{d}\right],$$

(5)

where $\bm{X}^{1},\bm{X}^{2}$ are drawn independently from $\mathcal{P}_{n}$.
```

## Proof

The source expands the likelihood ratio in the multivariate Hermite basis of $L^2(\nu)$: each Hermite coefficient is a moment of the signal, and summing the squared coefficients up to total degree $D$ and applying the multinomial theorem gives the displayed expectation (Section 2.3 and the proof of Theorem 2.6 of [[kunisky2020notes]]).

## Remarks

- The source writes the signal as `X`, the two independent draws as `X^1` and `X^2`, and the summation index as `d`; this note writes $\Xi$, $\Xi^1$, $\Xi^2$ and $j$, because $X$ is the matrix of training inputs and $d$ is the input dimension in this wiki.
- The sum is the degree-$D$ truncation of $\exp\langle\Xi^1,\Xi^2\rangle$ in the monomial basis, while the projection defining $\Lambda^{\le D}$ is taken in the Hermite basis (Remark 2.7 of [[kunisky2020notes]]).

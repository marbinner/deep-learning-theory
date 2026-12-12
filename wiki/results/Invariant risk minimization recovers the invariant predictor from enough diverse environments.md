---
type: result
summary: "With a latent linear target and independent noise, enough diverse training environments make a rank-r representation satisfy every training environment's normal equations exactly when it is invariant."
rigor: proved
kind: theorem
provenance: published
source: "[[arjovsky2019invariant]]"
locator: "Theorem 9"
assumes: ["[[Latent linear target with independent noise]]", "[[Training environments lie in linear general position]]"]
uses: ["[[Invariant predictor]]"]
about: ["[[Out-of-distribution generalization]]"]
models: ["[[Linear regression]]"]
independent-of: [initialization, regime]
review: draft
---

Let the label of an example be $y = z_1^\top \gamma + \varepsilon$ with $\varepsilon$ independent of the latent variable $z_1$ and $\mathbb{E}[\varepsilon] = 0$, and let the observed inputs be $x = M(z_1, z_2)$ for a matrix $M$ whose $z_1$ block is invertible, as in [[Latent linear target with independent noise]]. Let $\psi$ be a linear representation of rank $r > 0$, and let the training environments be a subset of all environments, of at least $d - r + \frac{d}{r}$ of them, that lies in linear general position of degree $r$, as in [[Training environments lie in linear general position]]. Then the normal equations of every training environment,

$$\psi\, \mathbb{E}\left[x x^\top\right] \psi^\top g = \psi\, \mathbb{E}\left[x y\right] \qquad \text{for every training environment},$$

hold if and only if $\psi$ elicits the invariant predictor $\psi^\top g$ for all environments, in the sense of [[Invariant predictor]].

```quote
Let $\Phi\in\mathbb{R}^{d\times d}$ have rank $r>0$. Then, if at least $d-r+\frac{d}{r}$ training environments ${\mathcal{E}_{\text{tr}}}\subseteq{\mathcal{E}_{\text{all}}}$ lie in linear general position of degree $r$, we have that $\Phi\,\mathbb{E}_{X^{e}}\left[{X^{e}}{X^{e}}^{\top}\right]\Phi^{\top}w=\Phi\,\mathbb{E}_{X^{e},Y^{e}}\left[{X^{e}}Y^{e}\right]$ (7) holds for all $e\in{\mathcal{E}_{\text{tr}}}$ iff $\Phi$ elicits the invariant predictor $\Phi^{\top}w$ for all $e\in{\mathcal{E}_{\text{all}}}$.
```

## Proof

In the source, Appendix B.3. Each training environment puts a vector $q$ in the null space of $\psi$; linear general position makes the span of these vectors too large for a rank-$r$ representation unless the representation already gives the invariant predictor.

## Remarks

- The source writes the representation as a bold `Phi`, the classifier as `w`, the scramble as `S` and the environments with a superscript, and numbers the normal equations (7); this note writes $\psi$, $g$, $M$, drops the superscript, and keeps the same equation.
- The number of training environments the theorem needs, more than $d - r + \frac{d}{r}$, grows linearly in the input dimension $d$ for a fixed rank $r$; the source calls this pessimistic and observes that in its experiments two environments often suffice (Section 4.2).
- The theorem is about the population normal equations, not about a finite sample: the environments enter through their second-moment matrices, and no sample size appears.
- The same assumptions of linearity, centered noise and independence appear in the Invariant Causal Prediction theorem the source builds on; the source's novelty is that no Gaussianity, causal graph or specific intervention type is assumed, and that scrambled setups are covered.
- [[kamath2021invariant]] show that the two-bit environments of their Colored MNIST abstraction fall outside the theorem, because a flip of the label cannot be written as independent additive noise, and that the scalar variant of the objective can fail there.
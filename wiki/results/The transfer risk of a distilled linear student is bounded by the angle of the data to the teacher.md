---
type: result
summary: In linear distillation the expected transfer risk is zero once the transfer set has at least d inputs, and is at most the tail probability of the angle to the teacher plus its power when it has fewer.
rigor: proved
kind: theorem
provenance: published
source: "[[phuong2021towards]]"
locator: "Theorem 3"
assumes: ["[[Knowledge distillation (definition)]]", "[[Linear teacher]]", "[[Linear predictor]]", "[[Cross-entropy loss]]", "[[Gradient flow (definition)]]", "[[Zero initialization]]", "[[Inputs with a density]]"]
independent-of: [regime]
quantity: ["[[Transfer risk]]"]
about: ["[[Knowledge distillation]]"]
review: draft
---

In the setting of [[A distilled linear student recovers the teacher's weight vector]], let $\hat h_X$ be the classifier of the student trained on the transfer set $X$, and let $R$ be its [[transfer risk|transfer risk]]. For an input $x$, let $\bar\alpha(w^\star, x) \in [0, \pi/2]$ be the unsigned angle between the teacher's weight vector and $x$, and let $P(\theta) = \mathbb{P}_{x \sim \mathcal{D}}[\bar\alpha(w^\star, x) \geq \theta]$ be the probability that a fresh input makes an angle of at least $\theta$ with the teacher's weight vector.

Then, when $n \geq d$,

$$\mathbb{E}_{X \sim \mathcal{D}^n}\left[R(\hat h_X)\right] = 0 ,$$

and for $n < d$ and every $\beta \in [0, \pi/2]$,

$$\mathbb{E}_{X \sim \mathcal{D}^n}\left[R(\hat h_X)\right] \leq P(\beta) + P(\pi/2 - \beta)^n .$$

```quote
For any training set $\mathbf{X}\in\mathbb{R}^{d\times n}$, let $\hat{h}_{\mathbf{X}}(\mathbf{x})=\mathds{1}{\left\{\hat{\mathbf{w}}^{\intercal}\mathbf{x}\geq 0\right\}}$
be the linear classifier learned by distillation from a teacher with weight vector $\mathbf{w}_{*}$.
Then, when $n\geq d$, it holds that

$\displaystyle\E_{\mathbf{X}\sim P_{\mathbf{x}}^{\otimes n}}{\left[R\big(\hat{h}_{\mathbf{X}}\big)\right]}$
$\displaystyle=0.$

(18)

For $n<d$, it holds for any $\beta\in[0,\pi/2]$ that

$\displaystyle\E_{\mathbf{X}\sim P_{\mathbf{x}}^{\otimes n}}{\left[R\big(\hat{h}_{\mathbf{X}}\big)\right]}$
$\displaystyle\leq p(\beta)+p(\pi/2-\beta)^{n}$
```

> [!notation]
> - $\bar\alpha(w^\star, x)$ — the unsigned angle between two vectors, in $[0, \pi/2]$.
> - $P(\theta)$ — the probability that a fresh input makes an angle of at least $\theta$ with the teacher's weight vector.
> - $\beta$ — an angle in $[0, \pi/2]$ at which the bound is evaluated.
> - $\varepsilon$ — how close the student's weight vector is to the distillation solution: the Appendix D extension of the theorem is stated for a student within $\varepsilon$ of it.
> - $\gamma$ — the ratio by which the bound decays per input in the margin case, below one.
> - $\kappa$ — the order of the polynomial tail of the angle distribution.

## Proof

In the source, Section 4.3. The risk is split at the angle $\beta$. An input whose angle to $w^\star$ is at least $\beta$ contributes at most $P(\beta)$. For the others, the student predicts as the teacher does unless every transfer input makes an angle of at least $\pi/2 - \beta$ with $w^\star$, an event of probability $P(\pi/2 - \beta)^n$ because the inputs are independent. The student's direction is within $\pi/2 - \beta$ of $w^\star$ by the strong monotonicity of [[Adding inputs never increases the angle between the distilled student and the teacher]], and the triangle inequality then puts the student on the teacher's side of the decision boundary.

## Remarks

- The source's `P_x` is the wiki's $\mathcal{D}$, and its `\E` is the expectation over the transfer set.
- The bound is for the expected transfer risk over the transfer set, at a fixed $n$ and $d$; it needs no limit in which either grows.
- The source instantiates the bound twice: for a distribution with an angular margin, where $P(\beta) = 0$ and the risk decays as $\gamma^n$ with $\gamma < 1$ (its Corollary 1), and for a distribution whose angle tail is polynomial of order $\kappa$, where the risk decays as $(\log n)^{\kappa} / n^{\kappa}$ (its Corollary 2).
- The source phrases the theorem for a student with infinitesimally small initialization. Its Appendix D extends it to a student whose weight vector is only $\varepsilon$-close to the distillation solution, as the deep linear student of Theorem 2 is, but that extension covers only $n < d$: for $n \geq d$ the teacher's weight vector is recovered exactly and the transfer risk is zero, even when the student is deep.

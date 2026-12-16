---
type: result
summary: For a weight matrix and mini-batch perturbations, the activity-perturbed forward gradient has average variance at most that of the weight-perturbed forward gradient, with an exact formula replacing fan-in by one.
rigor: proved
kind: proposition
provenance: published
source: "[[ren2023scaling]]"
locator: "Section 3.4 and Appendix 9, Propositions 3 and 4"
assumes: ["[[Forward gradient]]", "[[Activity-perturbed forward gradient]]", "[[Gaussian perturbations in the forward gradient]]"]
uses: ["[[Activity-perturbed forward gradient]]"]
quantity: ["[[Gradient estimation variance]]"]
review: draft
---

Let a weight matrix have fan-in $r$ and fan-out $c$, let the mini-batch size be $B$, and let $v_{\mathrm{g}}$ be the element-wise average variance of the true gradient and $s_{\mathrm{g}}$ the element-wise average squared gradient. Assume the perturbations of both estimators are independent zero-mean unit-variance Gaussian variables, so their fourth moment is three times the square of their variance ([[Gaussian perturbations in the forward gradient]]). For perturbations shared within the mini-batch, the average [[Gradient estimation variance]] of the weight-perturbed [[Forward gradient]] is

$$\frac{(rc+2)v_{\mathrm{g}}}{B} + (rc+1)s_{\mathrm{g}},$$

and that of the [[Activity-perturbed forward gradient]] is

$$\frac{(c+2)v_{\mathrm{g}}}{B} + (c+1)s_{\mathrm{g}}.$$

For perturbations independent across examples, the terms $(rc+1)s_{\mathrm{g}}$ and $(c+1)s_{\mathrm{g}}$ are replaced by $(rc+1)s_{\mathrm{g}}/B$ and $(c+1)s_{\mathrm{g}}/B$. Since $r\ge1$, the activity-perturbed average variance is at most the weight-perturbed average variance and is strictly smaller when $r>1$ and $s_{\mathrm{g}}>0$.

> [!notation]
> - $r$ — the fan-in of the weight matrix: the number of input units feeding each output unit.
> - $c$ — the fan-out of the weight matrix: the number of output units.
> - $v_{\mathrm{g}}$ — the element-wise average variance of the true gradient.
> - $s_{\mathrm{g}}$ — the element-wise average squared entry of the true gradient.

```quote
#### Proposition 3 .

Let $p\times q$ be the size of the weight matrix, the element-wise average variance of the weight perturbed gradient estimator with a batch size $N$ is $\frac{pq+2}{N}V+(pq+1)S$ if the perturbations are shared across the batch, and $\frac{pq+2}{N}V+\frac{pq+1}{N}S$ if they are independent, where $V$ is the element-wise average variance of the true gradient, and $S$ is the element-wise average squared gradient.
[...]
#### Proposition 4 .

Let $p\times q$ be the size of the weight matrix, the element-wise average variance of the activity perturbed gradient estimator with a batch size $N$ is $\frac{q+2}{N}V+(q+1)S$ if the perturbations are shared across the batch, and $\frac{q+2}{N}V+\frac{q+1}{N}S$ if they are independent, where $V$ is the element-wise average variance of the true gradient, and $S$ is the element-wise average squared gradient.
```

## Proof

The source proves the formulas in Appendix 9 by decomposing the variance with its Lemma 1 into three terms. The proofs use the Gaussian fourth moment, which sets the fourth moment of each perturbation to three times the square of its variance. The first term is the variance of the true gradient over inputs; the second is the perturbation variance of the estimator; the third measures correlation between perturbations of different examples in the batch. The difference between the two estimators is in the second term: activity perturbation sums over the output dimension $c$ instead of the number of entries $rc$ of the weight matrix, which accounts for the replacement of $rc$ by $c$ in the formulas.

## Remarks

The source states the result for one weight matrix and says the conclusion holds for a network with many weight matrices. It also notes that independent weight perturbation is much more expensive to compute than independent activity perturbation in a network.

---
type: definition
kind: object
axis: objective
summary: A scoring rule is proper when its expected value is largest for the true predictive distribution, and for no other, so that training with it rewards calibrated predictions.
source: "[[lakshminarayanan2017simple]]"
locator: "Section 2.2"
review: draft
---

A **scoring rule** is a function $u$ of a predictive distribution $\mathcal{P}$ over the labels and an outcome $(x, y)$ that says how good the prediction was, a higher value being better. It is **proper** when its expected value under the true distribution $q$ of the data is largest for the true distribution itself and for no other predictive distribution,

$$\mathbb{E}_{(x,y)\sim q}\bigl[ u(\mathcal{P}, (x,y)) \bigr] \le \mathbb{E}_{(x,y)\sim q}\bigl[ u(q, (x,y)) \bigr],$$

with equality if and only if $\mathcal{P} = q$. The training objective is the negative of the score, and the source trains by minimizing it.

```quote
Let a scoring rule be a function $S(p_{\mathbf{\theta}},(y,\mathbf{x}))$ that evaluates the quality of the predictive distribution $p_{\mathbf{\theta}}(y|\mathbf{x})$ relative to an event $y|\mathbf{x}\sim q(y|\mathbf{x})$ where $q(y,\mathbf{x})$ denotes the true distribution on $(y,\mathbf{x})$-tuples. The expected scoring rule is then $S(p_{\mathbf{\theta}},q)=\int q(y,\mathbf{x})S(p_{\mathbf{\theta}},(y,\mathbf{x}))dyd\mathbf{x}$. A proper scoring rule is one where $S(p_{\mathbf{\theta}},q)\leq S(q,q)$ with equality if and only if $p_{\mathbf{\theta}}(y|\mathbf{x})=q(y|\mathbf{x})$, for all $p_{\mathbf{\theta}}$ and $q$.
```

> [!notation]
> - $u(\mathcal{P}, (x, y))$ — the score that a predictive distribution $\mathcal{P}$ assigns to the outcome $(x, y)$, higher being better.
> - $\mathcal{P}$ — a predictive distribution over the labels; $\mathcal{P}(y \mid x)$ is its probability of the label $y$.
> - $q$ — the true distribution of the data.

## Remarks

- The definition is the one of the source. A proper scoring rule is maximized in expectation by the true distribution, so training against its negative rewards predictions that are calibrated as well as accurate.
- The log likelihood of a classification network with a softmax output is a proper scoring rule, and so is the Brier score; the source says both (Section 2.2). Which of them an experiment used is not fixed by the definition.
- The source writes the score as `S(p_{\mathbf{\theta}},(y,\mathbf{x}))` and the true distribution as `q(y,\mathbf{x})`; they are $u$, $\mathcal{P}$ and $q$ here. The source's score is maximized; the training objective of this wiki is a loss, which is its negative.
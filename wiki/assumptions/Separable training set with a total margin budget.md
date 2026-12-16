---
type: assumption
summary: The training sample is correctly classified by a neural network with a bias term, and some such network achieves positive class margins whose sum is a fixed budget.
axis: [data, architecture]
source: "[[cao2019learning]]"
locator: "Section 3.1 and Theorem 3"
review: draft
---

The hypothesis class $\mathcal{F}=\{f+b\}$ consists of neural networks $f$ with a bias $b\in\mathbb{R}^2$ for binary classification. All training examples are classified correctly, and some classifier in $\mathcal{F}$ achieves class margins $\gamma_1,\gamma_2>0$ whose sum is a fixed total margin budget $\gamma_1+\gamma_2=\beta$.

```quote
We consider the separable cases (meaning that all the training examples are classified correctly) because neural networks are often over-parameterized and can fit the training data well.
[...]
For binary classification, let $\mathcal{F}$ be a hypothesis class of neural networks with a bias term, i.e. $\mathcal{F}=\{f+b\}$ where $f$ is a neural net function and $b\in\mathbb{R}^{2}$ is a bias, with Rademacher complexity upper bound $\hat{\mathfrak{R}}_{j}(\mathcal{F})\leq\sqrt{\frac{\textup{C}(\mathcal{F})}{n_{j}}}$. Suppose some classifier $f\in\mathcal{F}$ can achieve a total sum of margins $\gamma_{1}^{\prime}+\gamma_{2}^{\prime}=\beta$ with $\gamma_{1}^{\prime},\gamma_{2}^{\prime}>0$.
```

> [!notation]
> - $\gamma_j$ — the margin of class $j$.
> - $\beta$ — the total margin budget $\gamma_1+\gamma_2$.

## Remarks

The source's Theorem 3 gives an explicit bias shift that achieves the optimal split of the budget for this hypothesis class. The separability condition is on the training sample; the bound also assumes the class-conditional distributions are unchanged between training and test.

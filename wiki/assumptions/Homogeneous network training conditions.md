---
type: assumption
summary: The regularity, homogeneity, exponential-tail loss and separability conditions under which the margin results for homogeneous networks are proved.
axis: [architecture, objective, algorithm, trajectory]
source: "[[lyu2020gradient]]"
locator: "Section 4.1, Assumptions (A1)–(A4), (S1) and (S5)"
uses: ["[[Homogeneous network]]"]
review: draft
---

For gradient flow, the source assumes the following.

- **(A1) Regularity.** For every fixed $x$, the function $\Phi(\,\cdot\,; x)$ is locally Lipschitz and admits a chain rule.
- **(A2) Homogeneity.** The network $\Phi$ is a [[homogeneous network]] of some order $L > 0$.
- **(A3) Exponential loss.** The margin loss is $\psi(u) = \exp(-u)$.
- **(A4) Separability.** There is a time $t_0$ such that $\mathcal{L}(\theta_{t_0}) < 1$.

For gradient descent, it assumes (A2)–(A4) and the following two conditions.

- **(S1) Smoothness.** For every fixed $x$, the function $\Phi(\,\cdot\,; x)$ is twice continuously differentiable on $\mathbb{R}^p \setminus \{0\}$.
- **(S5) Learning rate.** The learning rate is a sufficiently small constant.

> [!notation]
> - $\psi$ — the margin loss, a function of the margin $u$ of one example.
> - $u$ — the margin of one training example.
> - $t_0$ — the time from which the training loss is below the threshold.

## Remarks

- For the logistic and cross-entropy losses the threshold in (A4) is adjusted so that it still implies that every training example is classified correctly.
- The source extends the results to losses with an exponential tail, to cross-entropy, and to multi-homogeneous networks. The conditions above are the ones under which it states the main theorem.

---
type: definition
kind: object
summary: The problem of minimizing the parameter norm of a homogeneous network subject to every training example having a margin of at least one.
source: "[[lyu2020gradient]]"
locator: "Section 4.3, problem (P)"
uses: ["[[Homogeneous network]]"]
review: draft
---

Let $\Phi$ be a [[homogeneous network]] of order $L$ with parameters $\theta$, trained on data $(x_i, y_i)$ with $y_i \in \{-1, 1\}$. The margin of example $i$ is $q_i(\theta) = y_i \Phi(\theta; x_i)$, and the smallest margin is $q_{\min}(\theta) = \min_i q_i(\theta)$. The **maximum-margin problem for homogeneous networks** is

$$\min_{\theta} \frac{1}{2} \lVert \theta \rVert^2 \quad \text{such that} \quad q_i(\theta) \ge 1 \text{ for every } i .$$

```quote
To understand the implicit regularization effect, a natural question arises: what optimality property does the limit of normalized margin have? [...] For gradient flow under assumptions (A1) - (A4) or gradient descent under assumptions (S1), (A2) - (A4), (S5), any limit point $\bar{{\bm{\theta}}}$ of $\left\{\frac{{\bm{\theta}}(t)}{\|{\bm{\theta}}(t)\|_{2}}:t\geq 0\right\}$ is along the direction of a KKT point of the following constrained optimization problem (P): [...] $\min\quad\frac{1}{2}\|{\bm{\theta}}\|_{2}^{2}\quad\quad\quad\text{s.t.}\quad q_{n}({\bm{\theta}})\geq 1\qquad\forall n\in[N]$ [...] That is, for any limit point $\bar{{\bm{\theta}}}$, there exists a scaling factor $\alpha>0$ such that $\alpha\bar{{\bm{\theta}}}$ satisfies Karush-Kuhn-Tucker (KKT) conditions of (P). [...] Minimizing (P) over its feasible region is equivalent to maximizing the normalized margin over all possible directions. [...] Thus, proving the convergence to KKT points is perhaps the best we can hope for in our setting
```

> [!notation]
> - $q_i$ — the margin of training example $i$, $q_i(\theta) = y_i \Phi(\theta; x_i)$.
> - $q_{\min}$ — the smallest margin over the training set, $q_{\min}(\theta) = \min_i q_i(\theta)$.

## Remarks

- Minimizing the objective over the feasible set is equivalent to maximizing the normalized margin $q_{\min}(\theta) / \lVert \theta \rVert^L$ over all directions.

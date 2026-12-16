---
type: assumption
summary: The loss of a single-layer GCNN is Lipschitz, its gradient difference is bounded by the smoothness constant times the predictor-gradient difference, and it is bounded.
axis: objective
source: "[[verma2019stability]]"
locator: "Section 3.3"
review: draft
---

The loss $\ell(f,y)$ is Lipschitz and smooth with constants $\alpha_\ell>0$ and $\nu_\ell>0$: for predictors $f,f'$ and label $y$,

$$\lvert \ell(f,y)-\ell(f',y)\rvert\le \alpha_\ell \lvert f-f'\rvert,$$

and

$$\lvert \nabla\ell(f,y)-\nabla\ell(f',y)\rvert\le \nu_\ell \lvert \nabla f-\nabla f'\rvert.$$

The loss is bounded, $0\le \ell\le M$ for a constant $M$.

```quote
A uniform stable randomized algorithm $(A_{S},\beta_{m})$ with a bounded loss function $0\leq\ell(A_{S},\mathbf{z})\leq M$, satisfies following generalization bound with probability at-least $1-\delta$, over the random draw of $S$,$\mathbf{z}$ with $\delta\in(0,1)$, [...] $\ell-$Lipschitz Continuous and Smooth Loss Function: We also assume that the loss function is Lipschitz-continuous and smooth,

$$\begin{split}\big|\ell\big(f(\cdot),y\big)-\ell\big(f^{{}^{\prime}}(\cdot),y\big)\big|&\leq\alpha_{\ell}\big|f(\cdot)-f^{{}^{\prime}}(\cdot))\big|,\\
\mbox{and }\big|\nabla\ell\big(f(\cdot),y\big)-\nabla\ell\big(f^{{}^{\prime}}(\cdot),y\big)\big|&\leq\nu_{\ell}\big|\nabla f(\cdot)-\nabla f^{{}^{\prime}}(\cdot)\big|.\\
\end{split}$$
```

> [!notation]
> - $\alpha_\ell$ — the Lipschitz constant of the loss in its prediction argument.
> - $\nu_\ell$ — the smoothness constant of the loss, bounding the difference of its gradient by $\nu_\ell$ times the difference of the predictor gradient.
> - $M$ — an upper bound on the loss; $0\le \ell\le M$.

## Remarks

The source writes the loss as a function of $f(\cdot)$ and $y$, and states the smoothness inequality as $\lvert\nabla\ell(f(\cdot),y)-\nabla\ell(f'(\cdot),y)\rvert\le\nu_\ell\lvert\nabla f(\cdot)-\nabla f'(\cdot)\rvert$; the statement here writes the same inequality with predictors $f,f'$. The bound $0\le\ell\le M$ is stated in the source's Theorem 2 and used in Theorem 1 through the constant $M$.

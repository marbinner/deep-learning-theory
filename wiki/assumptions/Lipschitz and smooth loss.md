---
type: assumption
summary: The loss of a single-layer GCNN is Lipschitz, and its gradient difference is bounded by the smoothness constant times the predictor-gradient difference.
axis: objective
source: "[[verma2019stability]]"
locator: "Section 3.3"
review: draft
---

The loss $\ell(f,y)$ is Lipschitz and smooth with constants $\alpha_\ell>0$ and $\nu_\ell>0$: for predictors $f,f'$ and label $y$,

$$\lvert \ell(f,y)-\ell(f',y)\rvert\le \alpha_\ell \lvert f-f'\rvert,$$

and

$$\lvert \nabla\ell(f,y)-\nabla\ell(f',y)\rvert\le \nu_\ell \lvert \nabla f-\nabla f'\rvert.$$

```quote
$\ell-$Lipschitz Continuous and Smooth Loss Function: We also assume that the loss function is Lipschitz-continuous and smooth,

$$\begin{split}\big|\ell\big(f(\cdot),y\big)-\ell\big(f^{{}^{\prime}}(\cdot),y\big)\big|&\leq\alpha_{\ell}\big|f(\cdot)-f^{{}^{\prime}}(\cdot))\big|,\\
\mbox{and }\big|\nabla\ell\big(f(\cdot),y\big)-\nabla\ell\big(f^{{}^{\prime}}(\cdot),y\big)\big|&\leq\nu_{\ell}\big|\nabla f(\cdot)-\nabla f^{{}^{\prime}}(\cdot)\big|.\\
\end{split}$$
```

> [!notation]
> - $\alpha_\ell$ — the Lipschitz constant of the loss in its prediction argument.
> - $\nu_\ell$ — the smoothness constant of the loss, bounding the difference of its gradient by $\nu_\ell$ times the difference of the predictor gradient.

## Remarks

The source states these inequalities for the loss function and does not require the loss to be bounded in its uniform-stability theorem (Theorem 3). A bounded-loss condition appears in the source's Theorem 2, the stability-to-generalization bound used to derive Theorem 1; see [[Lipschitz smooth bounded loss]].

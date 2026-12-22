---
type: assumption
title: "Smooth loss of the end-to-end matrix with a Polyak–Łojasiewicz inequality"
summary: As a function of the end-to-end matrix of a linear network, the loss has a Lipschitz gradient and its squared gradient is at least a constant times its excess over the infimum.
axis: objective
source: "[[zhang2026global]]"
locator: "Assumption 1.1"
uses: ["[[Deep linear network (definition)]]"]
models: ["[[Deep linear network]]"]
implies: ["[[Loss of a linear network that is a differentiable function of its end-to-end matrix]]"]
review: draft
---

The training loss of a [[deep linear network (definition)|linear network]] is $\mathcal{L}(\theta) = \mathcal{J}(Z)$ for its end-to-end matrix $Z$, the function $\mathcal{J}$ is continuously differentiable and bounded below with infimum $\mathcal{J}^\star$, and there are constants $\beta > 0$ and $\kappa > 0$ such that for all matrices $Z$ and $Z'$

$$\lVert \nabla\mathcal{J}(Z) - \nabla\mathcal{J}(Z') \rVert_{\mathrm{F}} \le \beta \, \lVert Z - Z' \rVert_{\mathrm{F}} , \qquad \lVert \nabla\mathcal{J}(Z) \rVert_{\mathrm{F}}^2 \ge 2 \kappa \bigl( \mathcal{J}(Z) - \mathcal{J}^\star \bigr) .$$

```quote
There exist constants $L>0$ and $\kappa>0$ such that the loss $\ell$ is $L$-smooth and satisfies the $\kappa$-Polyak–Łojasiewicz inequality: $\left\lVert\nabla\ell(S)-\nabla\ell(S^{\prime})\right\rVert_{\mathrm{F}}\leq L\left\lVert S-S^{\prime}\right\rVert_{\mathrm{F}}$ for all $S,S^{\prime}$, and $\left\lVert\nabla\ell(S)\right\rVert_{\mathrm{F}}^{2}\geq 2\kappa\bigl(\ell(S)-\ell_{\star}\bigr)$ for all $S$.
```

> [!notation]
> - $\mathcal{J}$ — the loss as a function of the end-to-end matrix.
> - $Z$ — the end-to-end matrix of the linear network, $Z = W^{(L)} \cdots W^{(1)}$.
> - $\beta$ — the Lipschitz constant of the gradient of $\mathcal{J}$.
> - $\kappa$ — the constant of the Polyak–Łojasiewicz inequality for $\mathcal{J}$.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

## Remarks

- The inequality is asked of the loss as a function of the matrix $Z$. As a function of the weights the loss has saddle points and does not satisfy the [[Polyak-Lojasiewicz condition (definition)|inequality]] everywhere.
- The squared loss meets it for every dataset with a non-zero input: $\beta$ is then the largest eigenvalue and $\kappa$ the smallest positive eigenvalue of the second moment of the inputs. The inputs need not span the input space.

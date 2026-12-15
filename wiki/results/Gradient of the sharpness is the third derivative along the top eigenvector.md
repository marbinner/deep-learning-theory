---
type: result
summary: If the top Hessian eigenvalue is unique, the gradient of the sharpness is the third derivative of the loss evaluated twice on the top eigenvector.
rigor: proved
kind: lemma
provenance: published
source: "[[damian2023self]]"
locator: "Lemma 2"
about: ["[[Edge of stability]]"]
review: draft
---

Let $\mathcal{L}$ be the loss, three times continuously differentiable, as the source's setup states, $H(\theta)=\nabla_\theta^2\mathcal{L}(\theta)$ its Hessian, and suppose that the largest eigenvalue of $H(\theta)$ is unique at $\theta$. Let $u(\theta)$ be the eigenvector of that eigenvalue, taken with unit norm, as the source's equations (3) and (6) require. Then the sharpness $\lambda_{\max}(H(\theta))$ is differentiable at $\theta$ and

$$\nabla_\theta \lambda_{\max}(H(\theta))=\nabla_\theta^3\mathcal{L}(\theta)\bigl(u(\theta),u(\theta)\bigr).$$

```quote
Given a loss function $L(\theta)$, the sharpness is defined to be $S(\theta):=\lambda_{max}(\nabla^{2}L(\theta))$. When this eigenvalue is unique, the associated eigenvector is denoted by $u(\theta)$. [...]

Our key insight is that the missing term in the Taylor expansion of the gradient after diverging in the $u$ direction is $\nabla^{3}L(\theta)(u,u)$, which is conveniently equal to the gradient of the sharpness at $\theta$: [...]

Lemma 2 (Self-Stabilization Property). If the top eigenvalue of $\nabla^{2}L(\theta)$ is unique, then the sharpness $S(\theta)$ is differentiable at $\theta$ and $\nabla S(\theta)=\nabla^{3}L(\theta)(u(\theta),u(\theta))$.
```

> [!notation]
> - $u(\theta)$ — the unit eigenvector of the largest Hessian eigenvalue, when that eigenvalue is unique.
> - $C^{3}$ — the class of functions with continuous derivatives up to the third order; the source's setup puts the loss in it.

## Proof

By differentiating the eigenvalue equation and contracting with the eigenvector (this note's own proof, the source states Lemma 2 without one): differentiating $H(\theta)u(\theta)=\lambda_{\max}(H(\theta))u(\theta)$ with respect to $\theta$ gives $\nabla^2_\theta\mathcal{L}\,\nabla_\theta u+\nabla^3_\theta\mathcal{L}(u,\cdot)=\nabla_\theta\lambda_{\max}\,u+\lambda_{\max}\nabla_\theta u$ in each slot, and taking the inner product with $u$ kills the two terms in $\nabla_\theta u$ against each other and leaves $u^\top\nabla^3_\theta\mathcal{L}(u,\cdot)=\nabla_\theta\lambda_{\max}$, since $u$ is the top eigenvector. The source uses the identity without proving it, in the proof of Lemma 12, where it writes $\nabla S(\theta)=\nabla^3 L(\theta)(u(\theta),u(\theta))$.

## Remarks

- The source works under $L\in C^{3}(\mathbb{R}^{d})$, stated once in its Section 3 (Setup) for every result that follows. Three derivatives are what the identity needs: the third derivative of the loss appears in it. The source goes further where it uses the identity a second time, in the proof of Lemma 12, which bounds the second derivative of the sharpness and so appeals to Assumption 3, bounding the Lipschitz constant of $\nabla^{3}L$; that is a use of the identity, not a condition on it, and this note states neither Assumption 3 nor the class $C^{3}$ as a separate condition note.
- The source's Definition 1 names $u(\theta)$ as "the associated eigenvector" and nowhere fixes its length, so the word *unit* is this note's, and the source's Lemma 2 as quoted needs it: $\nabla^{3}L(u,u)$ scales with the square of the length of $u$ while $\nabla S$ does not. The normalization is the one the source's own formulas use: equation (3) at line 222 comes from $x_{t}:=u\cdot(\theta_{t}-\theta^{\star})$ (line 171) and the quadratic-rule update $x_{t+1}\approx x_{t}-\eta S(\theta_{t})x_{t}$ (line 194), and equation (6) of the predicted dynamics is built on the same $u_{t}$; the toy model of Appendix B writes $\nabla^{2}L_{t}=S_{t}u_{t}u_{t}^{t}$ with $u_{t}=[1,0,0]$ (line 790), and the eigenvector-derivative bound of Lemma 12 (lines 1170-1173) is the formula for a normalized eigenvector field.
- The source writes the sharpness as `S(\theta)`; the wiki writes it $\lambda_{\max}(H)$.
- The identity says that moving along the top eigenvector changes the sharpness at first order, and that the direction of that change is the third derivative of the loss along the same vector. This is the term that is missing from a quadratic Taylor expansion.

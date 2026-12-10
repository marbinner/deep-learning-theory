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

Let $\mathcal{L}$ be a loss, $H(\theta)=\nabla_\theta^2\mathcal{L}(\theta)$ its Hessian, and suppose that the largest eigenvalue of $H(\theta)$ is unique at $\theta$. Let $u(\theta)$ be the unit eigenvector of that eigenvalue. Then the sharpness $\lambda_{\max}(H(\theta))$ is differentiable at $\theta$ and

$$\nabla_\theta \lambda_{\max}(H(\theta))=\nabla_\theta^3\mathcal{L}(\theta)\bigl(u(\theta),u(\theta)\bigr).$$

> [!notation]
> - $u(\theta)$ — the unit eigenvector of the largest Hessian eigenvalue, when that eigenvalue is unique.

## Proof

The source states this as Lemma 2, without a proof. It follows by differentiating the eigenvalue equation $H(\theta)u(\theta)=\lambda_{\max}(H(\theta))u(\theta)$ with respect to $\theta$ and using that $u(\theta)$ has unit norm. The source uses the identity in its proof of Lemma 12, where it writes $\nabla S(\theta)=\nabla^3 L(\theta)(u(\theta),u(\theta))$.

## Remarks

- The source writes the sharpness as `S(\theta)`; the wiki writes it $\lambda_{\max}(H)$.
- The identity says that moving along the top eigenvector changes the sharpness at first order, and that the direction of that change is the third derivative of the loss along the same vector. This is the term that is missing from a quadratic Taylor expansion.

---
type: definition
kind: object
summary: The eigenspace of the Hessian belonging to the eigenvalue two over the step size, the directions in which gradient descent oscillates when several eigenvalues are at the threshold.
axis: algorithm
source: "[[cohen2025understanding]]"
locator: "Appendix A.2.1, Definition 2"
review: draft
---

Let $\mathcal{L}$ be the training loss of [[Gradient descent (definition)|gradient descent]] at step size $\eta>0$, and let $H(\theta)=\nabla_\theta^2\mathcal{L}(\theta)$ be its Hessian at the parameters $\theta$. The **critical subspace** $\mathcal{U}(\theta)$ is the Hessian's eigenspace for the stability threshold $2/\eta$:

$$\mathcal{U}(\theta):=\ker\left[H(\theta)-\tfrac{2}{\eta}I\right]=\left\{u:H(\theta)\,u=\tfrac{2}{\eta}u\right\}.$$

When exactly one eigenvalue sits at the threshold, $\mathcal{U}(\theta)$ is the line spanned by the top eigenvector; when several do, the individual eigenvectors are not identifiable, any combination of them being an eigenvector too, and the subspace is what is identifiable.

> [!notation]
> - $\mathcal{U}(\theta)$ — the eigenspace of $H(\theta)$ for the eigenvalue $2/\eta$; the source writes it `\mathcal{U}(w)`.
> - $u$ — a vector of the critical subspace, a Hessian eigenvector with eigenvalue $2/\eta$.

```quote
When the Hessian has multiple eigenvalues at $2/\eta$, the corresponding eigenvectors are not individually identifiable, since any linear combination of eigenvectors is also an eigenvector. Instead, what is identifiable is the corresponding eigenspace, i.e. the linear subspace comprising all such eigenvectors. We refer to this eigenspace as the critical subspace: [...] Given weights $w\in\mathbb{R}^{d}$, the critical subspace $\mathcal{U}(w)\subseteq{\mathbb{R}^{d}}$ is defined as the Hessian's eigenspace corresponding to the eigenvalue $2/\eta$
```

## Remarks

- The source writes the parameters as `w` and the sharpness as `S(w)`; the wiki writes $\theta$ and $\lambda_{\max}(H(\theta))$.
- The source's [[Central flow of gradient descent|central flow]] with several unstable eigenvalues is built on this subspace: the oscillation covariance is supported in $\mathcal{U}(\theta)$, and its strength is the solution of a semidefinite complementarity problem over $\mathcal{U}(\theta)$ (Appendix A.2.2, Eq. (70); see [[The strength of the central flow at several unstable eigenvalues solves a semidefinite complementarity problem]]).
- [[One Hessian eigenvalue at the edge of stability]] is the special case in which $\mathcal{U}(\theta)$ is one-dimensional.
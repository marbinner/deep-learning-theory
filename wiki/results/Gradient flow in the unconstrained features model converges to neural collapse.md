---
type: result
summary: With the squared loss and free last-layer features, gradient flow from an explicit subspace converges to strong neural collapse if the initial classifier has rank at least one less than the number of classes.
rigor: proved
kind: theorem
provenance: published
source: "[[mixon2022neural]]"
locator: "Theorem 3"
assumes: ["[[Unconstrained last-layer features]]", "[[Balanced class sizes]]"]
uses: ["[[Strong neural collapse]]", "[[The four properties of neural collapse]]"]
review: draft
---

Consider the [[Unconstrained last-layer features|unconstrained last-layer features]] with [[Balanced class sizes|balanced classes]], trained by gradient flow on the empirical risk with the squared loss. Start the flow at a point of the subspace

$$\mathcal{T} = \left\{(\Phi,W^{(L)},b^{(L)}) : \Phi = \frac{1}{\sqrt{N}}\left(W^{(L)}\otimes\mathbf{1}_N\right)^\top,\ \mathbf{1}_C^\top W^{(L)} = 0,\ b^{(L)} \text{ a multiple of } \mathbf{1}_C\right\}.$$

Then the trajectory stays in $\mathcal{T}$. If the initial classifier $W^{(L)}_0$ has $\operatorname{rank}W^{(L)}_0 \ge C-1$, the limit of the trajectory exhibits [[Strong neural collapse|strong neural collapse]], and therefore the four properties of [[The four properties of neural collapse|neural collapse]].

> [!notation]
> - $\mathcal{T}$ — the invariant subspace of the feature, classifier and bias variables.
> - $G$ — the Gram matrix $W^{(L)}W^{(L)\top}$ of the classifier.
> - $\Pi$ — the orthogonal projection onto the kernel of $W^{(L)\top}_0$.

## Proof

The source proves it in Theorem 3. Part (a) shows that the gradient of the empirical risk at a point of $\mathcal{T}$ lies in $\mathcal{T}$, by direct computation. Part (b) integrates the flow on $\mathcal{T}$: the bias approaches a constant vector and the classifier follows $\mathrm{d}W^{(L)}/\mathrm{d}t = \sqrt{N}W^{(L)} - W^{(L)}W^{(L)\top}W^{(L)}$. Part (c) studies $G = W^{(L)}W^{(L)\top}$, which obeys $\mathrm{d}G/\mathrm{d}t = 2\sqrt{N}G - 2G^2$; each positive eigenvalue of $G(0)$ tends to $\sqrt{N}$ and each zero eigenvalue stays zero. Hence $G(t)$ tends to $\sqrt{N}(I-\Pi)$. The condition $\operatorname{rank}W^{(L)}_0\ge C-1$ and the constraint $\mathbf{1}_C^\top W^{(L)}_0 = 0$ force the kernel of $W^{(L)\top}_0$ to be the span of $\mathbf{1}_C$, so the limit satisfies the first defining equation of strong neural collapse; the other two follow from the limits of $\Phi$ and $b^{(L)}$.

## Remarks

The theorem starts the flow inside $\mathcal{T}$; it does not show that gradient descent on a deep network, or gradient flow from an arbitrary initialization, reaches $\mathcal{T}$. The paper's Theorem 2 analyses the initial trajectory from a small initialization as an approximation to the nonlinear flow, and its Figure 2 measures the distance to $\mathcal{T}$ in a small simulation. The conclusion is about the squared loss; [[zhu2021geometric]] treat the cross-entropy loss in the same model.

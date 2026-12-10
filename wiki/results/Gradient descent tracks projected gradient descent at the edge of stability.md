---
type: result
summary: For full-batch gradient descent whose loss meets the source's assumptions, the gradient descent trajectory tracks projected gradient descent on the set where the sharpness is at most two over the step size.
rigor: proved
kind: theorem
provenance: published
source: "[[damian2023self]]"
locator: "Section 1.2"
about: ["[[Edge of stability]]", "[[Self-stabilization]]"]
assumes: ["[[Gradient descent (definition)]]", "[[No explicit regularization]]", "[[Progressive sharpening along the constrained trajectory]]"]
independent-of: [data, target, architecture, initialization, regime]
uses: ["[[The predicted dynamics track the loss, the sharpness and the deviation from the constrained trajectory]]"]
explains: ["[[Edge of stability]]"]
shows: ["[[Edge of stability]]"]
review: draft
---

Let $\mathcal{L}$ be the training loss, $\eta$ the step size, and let $\theta_t$ be the iterates of full-batch [[Gradient descent (definition)|gradient descent]], with no explicit regularization ([[No explicit regularization]]). Let $\mathcal{M}$ be the set of stable points, where the sharpness $\lambda_{\max}(H(\theta))\le 2/\eta$ and the gradient of $\mathcal{L}$ has no component along the top Hessian eigenvector, and let $\theta^\dagger_t$ be the iterates of projected gradient descent on $\mathcal{M}$:

$$\theta^\dagger_{t+1}=\mathrm{proj}_{\mathcal{M}}\bigl(\theta^\dagger_t-\eta\nabla_\theta\mathcal{L}(\theta^\dagger_t)\bigr).$$

Under the conditions of [[The predicted dynamics track the loss, the sharpness and the deviation from the constrained trajectory]], gradient descent is the constrained trajectory plus the predicted dynamics $\hat v_t$ of that theorem up to $O(\varepsilon\delta)$, and the predicted dynamics have norm $O(\delta)$ (Lemma 17 of the source), so the two trajectories stay within $O(\delta)$ of each other. In this sense gradient descent implicitly solves the constrained minimization problem

$$\min_\theta\mathcal{L}(\theta)\qquad\text{subject to}\qquad\lambda_{\max}\bigl(H(\theta)\bigr)\le 2/\eta,$$

where $\varepsilon$ and $\delta$ are the small quantity and the deviation scale of [[The predicted dynamics track the loss, the sharpness and the deviation from the constrained trajectory]].

> [!notation]
> - $\mathcal{M}$ — the set of stable points: where the sharpness is at most $2/\eta$ and the gradient of the loss has no component along the top Hessian eigenvector.
> - $\mathrm{proj}$ — the orthogonal projection onto a set, as in $\mathrm{proj}_{\mathcal{M}}$.

```quote
In this work we explain the second stage, "edge of stability." We identify a new implicit bias of gradient descent which we call self-stabilization. Self-stabilization is the mechanism by which the sharpness remains bounded around $2/\eta$, despite the continued force of progressive sharpening, and by which the gradient descent dynamics do not diverge, despite instability. [...] As a consequence, we show that gradient descent implicitly solves the constrained minimization problem [...] then the gradient descent trajectory $\{\theta_{t}\}$ tracks the following projected gradient descent (PGD) trajectory $\{\theta^{\dagger}_{t}\}$ which solves the constrained problem.
```
## Proof

The source states the result in Section 1.2 and proves it as Theorem 1: under the assumptions of [[The predicted dynamics track the loss, the sharpness and the deviation from the constrained trajectory]], the deviation $\theta_t-\theta^\dagger_t$ stays within $O(\varepsilon\delta)$ of the bounded predicted dynamics, so the trajectory tracks the constrained trajectory.

## Remarks

- The source writes the sharpness as `S(\theta)`, the loss as `L` and the stable set as `\mathcal{M}`; the wiki writes the sharpness $\lambda_{\max}(H)$, the loss $\mathcal{L}$ and keeps $\mathcal{M}$.
- The condition that the gradient of the loss has no component along the top Hessian eigenvector is added so that the constrained trajectory is not unstable, and the source says it does not affect the stationary points of the constrained problem.
- This is the statement of the mechanism the page is about; the quantitative version, with the loss, sharpness and deviation tracked, is [[The predicted dynamics track the loss, the sharpness and the deviation from the constrained trajectory]].

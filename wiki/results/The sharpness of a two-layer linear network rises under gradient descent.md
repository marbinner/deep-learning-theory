---
type: result
summary: For a two-layer linear network under conditions on the data and the targets, the sharpness rises strictly at every step of gradient descent until it reaches one over the step size.
rigor: proved
kind: theorem
provenance: published
source: "[[li2022analyzing]]"
locator: "Theorem 3"
assumes: ["[[Two-layer linear network (definition)]]", "[[Squared loss]]", "[[Binary labels and a Gram matrix of order n]]", "[[Labels realized by a two-layer linear network]]", "[[Bounded spectrum of the data Gram matrix]]", "[[Targets aligned with the data Gram matrix]]", "[[Mild overparameterization in the width]]", "[[Symmetric initialization of a two-layer linear network]]", "[[Sharpness below the stability threshold]]", "[[Gradient descent (definition)]]"]
about: ["[[Progressive sharpening]]"]
shows: ["[[Progressive sharpening]]"]
review: draft
---

Consider a [[Two-layer linear network (definition)|two-layer linear network]] of width $m$ trained with the [[Squared loss|squared loss]] by full-batch [[Gradient descent (definition)|gradient descent]] at step size $\eta$, from a symmetric initialization. Let $X$ be the data matrix, $Y$ the targets, and let $\Lambda(t)$ be the sharpness of the loss at iterate $t$, which the source shows is the largest eigenvalue of the Gram matrix $M(t)$. The source assumes [[binary labels and a Gram matrix of order n]], that the labels are realized by the network ([[labels realized by a two-layer linear network]]), [[bounded spectrum of the data Gram matrix]], [[targets aligned with the data Gram matrix]], [[mild overparameterization in the width]], and a step size below the [[sharpness below the stability threshold|stability threshold]], so that the sharpness starts below $2/\eta$. With $\lambda_r = \lambda_{\min}(X^\top X) > 0$ and $\lambda_1 = \lambda_{\max}(X^\top X) = \Theta(n)$, the paper proves that for $t = 1, \dots, t_0 - 1$, where $t_0$ is the first time the residual $D(t)$ has $\lVert D(t) \rVert^2 = O(\varepsilon^2)$ or $\lambda_{\max}(M^\star(t)) > 1/\eta$,

$$\Lambda^\star(t+1) - \Lambda^\star(t) > 0,$$

that is, the sharpness increases strictly at every step. Here $M^\star(t)$ is the Gram matrix $M(t)$ plus a second-order term of size $O(1/m)$, which the paper shows approximates the sharpness; the theorem therefore states the increase of the sharpness as the increase of the largest eigenvalue of $M^\star(t)$, and the proof reaches the threshold $1/\eta$ rather than $2/\eta$.

```quote
Suppose Assumption C.1, C.2 hold. Suppose $\lambda_{r}=\lambda_{\min}(\mathbf{X}^{\top}\mathbf{X})>0,\lambda_{1}=\lambda_{\max}(\mathbf{X}^{\top}\mathbf{X})=\Theta(n)$. For any $\epsilon>0$, if $m=\Omega(\frac{n^{2}}{\lambda_{r}^{2}})$, and $n=\max\{\Omega(\frac{\lambda_{r}}{\kappa^{2}}),\Omega(\frac{\lambda_{r}^{2}}{\kappa^{2}}),\Omega(\frac{\lambda_{r}^{2}}{\kappa^{4}\epsilon^{2}}),\Omega(\frac{\lambda_{r}^{4}}{\kappa^{4}\epsilon^{2}})\}$, we have the following properties for $t=1,2,...,t_{0}-1$ where $t_{0}$ is the time when $\|{\bm{D}}(t)\|^{2}=O(\epsilon^{2})$ or $\lambda_{\max}({\bm{M}}^{*}(t))>1/\eta$ for the first time. [...] The first assumption is about the eigenvalue spectrum of $\mathbf{X}^{\top}\mathbf{X}$.
```

> [!notation]
> - $Y$ — the vector of the training labels, in $\mathbb{R}^{n}$.
> - $M$ — the Gram matrix of the network at iterate $t$: $\frac{2}{mn}\bigl(\lVert a \rVert^2 X^\top X + X^\top W^\top W X\bigr)$, whose largest eigenvalue is the sharpness.
> - $M^\star$ — the Gram matrix $M(t)$ plus the second-order term $-\frac{4\eta}{n^2 m}(D(t)^\top F(t)) X^\top X$.
> - $D$ — the residual vector $F - Y$, where $F$ holds the network's predictions on the training inputs.
> - $F$ — the vector of the network's predictions on the $n$ training inputs.
> - $\varepsilon$ — the accuracy parameter of Theorem 3: the scale of the residual at which the sharpness stops rising.

## Remarks

- The theorem is the first proof of progressive sharpening for a neural network objective that the paper of [[cohen2021gradient]] states as an observation. The source names the theorem after the phenomenon, "Theorem 3 (Progressive Sharpening)", and its abstract describes the increase of the sharpness until it reaches $2/\eta$ as the progressive sharpening phase and the hovering around it as the edge-of-stability regime.
- The proof only reaches the threshold $1/\eta$: the source writes that the experiments show the progressive sharpening phase continues until the sharpness crosses $2/\eta$, and that extending the result to $2/\eta$ is open.
- The width condition $m = \Omega(n^2)$ is a feature of the proof: the source notes that it is similar to the NTK regime in that the parameters do not move far from the initialization, but that the analysis can go beyond NTK.
- The source's informal Theorem 1 states the same increase under Assumptions 4.1 and 4.2, with the same termination at $1/\eta$ or a small loss; Theorem 3 in Appendix C states it with the Gram matrix $M^\star(t)$.
- The source's proof tracks the dynamics of the residual through Lemma C.3 (the residual converges independently in each eigendirection of $X^\top X$), Lemmas C.4 and C.5 (the squared norm of the output layer grows), and Lemma C.6 (the sharpness grows).

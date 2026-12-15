---
type: result
summary: If the feature map of a kernel method is updated to reduce the next step's squared loss, a positive feature learning rate accelerates the fall of the loss, and the final kernel is the initial kernel plus a multiple of the label kernel.
rigor: heuristic
provenance: published
source: "[[shan2021theory]]"
locator: "Section 4.1, Eqs. (5) to (7)"
assumes: ["[[Squared loss]]", "[[Optimal feature evolution]]", "[[Zero output at initialization]]"]
independent-of: [data, target, architecture, regime]
quantity: ["[[Kernel-target alignment]]"]
about: ["[[Kernel alignment during training]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Consider [[Kernel gradient descent|kernel gradient descent]] on the [[Squared loss|squared loss]] with a feature map $\Psi_t$ that follows [[Optimal feature evolution]] with rate $\gamma$. Write $K_t = \Psi_t^\top \Psi_t$ for the kernel on the training inputs, $f_t$ for the outputs there and $\Delta_t = f_t - y$ for the error. In continuous time the error and the features follow

$$\dot\Delta_t = -\eta K_t \Delta_t, \qquad \dot\Psi_t = \gamma\eta\, \Psi_t \Delta_t \Delta_t^\top,$$

and the matrix $C = \gamma \Delta_t \Delta_t^\top + K_t$ is constant in time. Then:

- For $\gamma > 0$ the loss falls at least as fast as with the frozen kernel,
$$\frac{1}{2}\frac{\mathrm{d}}{\mathrm{d}t}\lVert \Delta_t \rVert^2 = -\eta\, \Delta_t^\top\bigl[K_0 + \gamma(yy^\top - \Delta_t \Delta_t^\top)\bigr]\Delta_t \le -\eta\, \Delta_t^\top K_0 \Delta_t .$$
- As the loss tends to zero, the kernel tends to
$$K_\infty = \gamma\, yy^\top + \Psi_0^\top \Psi_0,$$
the conserved matrix at its initial value. The source writes this as its Eq. (7), $K_\infty = \gamma yy^\top + K_0$, with $K_0 = \Psi_0^\top \Psi_0$ the initial kernel; its Appendix B evaluates the conserved matrix at the initial condition as if the initial output were zero. When the output at initialization is zero, so that $K_0$ is the kernel of the initial features as written, the kernel gains a part in the direction of the labels that grows with $\gamma$: the bilinear form of the final kernel in that direction, $y^\top K_\infty y$, exceeds $y^\top \Psi_0^\top \Psi_0 y$ by $\gamma\lVert y \rVert^4$.

> [!notation]
> - $\Delta_t$ — the error of the outputs on the training inputs at time $t$, $\Delta_t = f_t - y$.
> - $C$ — the conserved matrix of the model, $C = \gamma \Delta_t \Delta_t^\top + K_t$, which equals the final kernel.

```quote
In order to formulate a toy model of “optimal” feature evolution for accelerating learning, we consider the case where the feature map is explicitly updated via gradient descent on $\mathcal{L}_{t+1}$ to accelerate learning, i.e.

$$\bm{\Psi}_{t+1}=\bm{\Psi}_{t}-\gamma\frac{\partial L_{t+1}}{\partial\bm{\Psi}}|_{\bm{\Psi}_{t}}.$$

(5)

Here, $\gamma$ is a scalar which we hereafter refer to as the “feature learning rate”. [...] one can identify the final kernel

$$\bm{K}_{\infty}=\gamma\bm{y}\bm{y}^{T}+\bm{K}_{0}.$$

(7)

Further, we can verify that increasing $\gamma$ is indeed beneficial to training dynamics by noting that $\frac{1}{2}\frac{d}{dt}{|\bm{\Delta}|^{2}}=-\eta\bm{\Delta}^{\top}\left[\bm{K}_{0}+\gamma(\bm{y}\bm{y}^{\top}-\bm{\Delta}\bm{\Delta}^{\top})\right]\bm{\Delta}\leq-\eta\bm{\Delta}^{\top}\bm{K}_{0}\bm{\Delta}$, which shows that positive $\gamma$ accelerates the convergence of the loss.
```

## Derivation

In the source, Appendix B. The discrete update of the features is expanded to first order in the learning rate, which gives the pair of differential equations above. The conservation law follows by differentiating $\gamma \Delta_t \Delta_t^\top + K_t$ and substituting the two equations. The final kernel follows from the conservation law and from the loss tending to zero, which gives $\Delta_\infty = 0$ and so $C = K_\infty$; the source evaluates $C$ at the initial condition, where its Appendix B writes the output as zero and $\Delta_0 = -y$, which gives $K_\infty = \gamma yy^\top + \Psi_0^\top \Psi_0$; the zero initial output is the note's reading of that step, recorded as [[Zero output at initialization]]. The source solves the scalar case exactly with a logistic curve and extends the argument to the matrix case by diagonalizing $C$ (Eqs. (31) to (42)).

## Remarks

- The model is not a network: the features are updated by a rule chosen to accelerate the next step, not by the gradient of the loss with respect to the parameters of a particular architecture. The source calls it a toy model and uses it to say what alignment is good for, not to derive the alignment of a trained network.
- The result is a derivation, not a theorem: the source states it in the continuous-time limit and does not prove that a network follows the rule. The paper's limitations section says that its derivations rest on heuristic assumptions and ansatzes.
- The source writes `\bm{K}`, `\bm{\Psi}`, `\bm{\Delta}` and `P` for the kernel, the feature map, the error and the number of examples; this note writes $K_t$, $\Psi_t$, $\Delta_t$ and $n$ in the wiki's notation.
- The final kernel is aligned with the labels but not equal to the label kernel: the initial kernel $K_0$ remains in the sum, which is why the source says that even at infinite time the kernel is not fully aligned (Section 5.1).
- The source does not compare the normalized [[Kernel-target alignment]] of the two kernels; the bilinear-form comparison above is a consequence of Eq. (7), not the source's own claim.
- The identity $K_\infty = \gamma yy^\top + \Psi_0^\top \Psi_0$ is the source's Eq. (7) with its conserved matrix identified with the final kernel and evaluated at the initial condition. The source's Appendix B evaluates that initial condition with a zero initial output, but never states it as a condition of the model; the note records the step as [[Zero output at initialization]], which the source itself does not cite here.

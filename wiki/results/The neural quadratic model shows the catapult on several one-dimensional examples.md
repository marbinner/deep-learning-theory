---
type: result
summary: On the neural quadratic model trained on several one-dimensional examples, the catapult occurs only in the top eigendirection of the tangent kernel, or in both of two analysed directions, depending on the learning rate.
rigor: proved
kind: theorem
provenance: published
source: "[[zhu2024quadratic]]"
locator: "Theorem 3"
assumes: ["[[Neural quadratic model (definition)]]", "[[Squared loss]]", "[[Gradient descent (definition)]]", "[[Width much larger than the data]]", "[[One-dimensional inputs]]"]
independent-of: ["target", "initialization"]
about: ["[[Catapult phase]]"]
models: ["[[Two-layer network]]"]
review: draft
---

Train the [[Neural quadratic model (definition)|neural quadratic model]] of a two-layer fully connected ReLU network of width $m$ with the [[Squared loss|squared loss]] on several one-dimensional training examples by full-batch [[Gradient descent (definition)|gradient descent]] at fixed step size $\eta$, with the width much larger than the data, $m \gg \max\{d, n\}$ ([[Width much larger than the data]]) and the input dimension $d = 1$ with not all inputs zero ([[One-dimensional inputs]]). Let $\lambda_1(0) \ge \lambda_2(0)$ be the two largest eigenvalues of the tangent kernel at initialization, on the two orthogonal eigendirections $p_1, p_2$ the source analyses, and let $\varepsilon = \Theta(\log m/\sqrt{m})$. Then, with high probability over the random initialization:

- For $\eta \in \left[\frac{2+\varepsilon}{\lambda_1(0)}, \frac{2-\varepsilon}{\lambda_2(0)}\right]$, the [[Catapult mechanism|catapult]] occurs only in the eigendirection $p_1$: the loss component $\Pi_1\mathcal{L}$ increases to the order $\Omega\!\left(\frac{m(\eta\lambda_1(0)-2)^2}{\log m}\right)$ and then decreases to $O(1)$.
- For $\eta \in \left[\frac{2+\varepsilon}{\lambda_2(0)}, \frac{4-\varepsilon}{\lambda_1(0)}\right]$, the catapult occurs in both eigendirections $p_1$ and $p_2$: the loss component $\Pi_i\mathcal{L}$ for $i = 1, 2$ increases to the order $\Omega\!\left(\frac{m(\eta\lambda_i(0)-2)^2}{\log m}\right)$ and then decreases to $O(1)$.

> [!notation]
> - $p_1, p_2$ — the two orthogonal eigendirections of the tangent kernel the source analyses.
> - $\Pi_i\mathcal{L}$ — the loss projected on the eigendirection $p_i$, $\Pi_i\mathcal{L} = \frac{1}{2}\langle f_{\mathrm{quad}}-y, p_i\rangle^2$, with $f_{\mathrm{quad}}$ the model's output.

```quote
#### Theorem 3 (Catapult dynamics on multiple training examples) .
Supposing Assumption 1 holds, consider training the NQM Eq. (10) with squared loss on multiple training examples by GD. Then, with high probability over random initialization we have [...] with $\eta\in\left[\frac{2+\epsilon}{\lambda_{1}(0)},\frac{2-\epsilon}{\lambda_{2}(0)}\right]$ , the catapult only occurs in eigendirection ${\boldsymbol{p}}_{1}$: $\Pi_{1}{\mathcal{L}}$ increases to the order of $\Omega\left(\frac{m(\eta\lambda_{1}(0)-2)^{2}}{\log m}\right)$ then decreases to $O(1)$; [...] with $\eta\in\left[\frac{2+\epsilon}{\lambda_{2}(0)},\frac{4-\epsilon}{\lambda_{1}(0)}\right]$, the catapult occurs in both eigendirections ${\boldsymbol{p}}_{1}$ and ${\boldsymbol{p}}_{2}$: $\Pi_{i}{\mathcal{L}}$ for $i=1,2$ increases to the order of $\Omega\left(\frac{m(\eta\lambda_{i}(0)-2)^{2}}{\log m}\right)$ then decreases to $O(1)$, where $\epsilon=\Theta\left(\frac{\log m}{\sqrt{m}}\right)$.
```

## Proof

In the source, Section 3.2, with the proof in its Appendix K. The dynamics projected on the two eigendirections reduce to the same equations as the single-example case, and the source follows the proof of [[The neural quadratic model shows the catapult on one training example|Theorem 1]] in each direction.

## Remarks

- The source's Assumption 1 is the one-dimensional input condition this note links as [[One-dimensional inputs]]; the source states it as "The input dimension $d=1$ and not all $x_i$ is $0$".
- The source analyses the case $2/\lambda_2(0) < 4/\lambda_1(0)$, in which the catapult can occur in both directions; it says the other case follows directly from the same results.
- This is the proved version of what [[zhu2024catapults]] observe empirically for networks: the spike in the training loss occurs in the top eigenspace of the tangent kernel ([[The catapult occurs in the top eigenspace of the tangent kernel]]).
- The result is for the neural quadratic model, not for the network itself; the source verifies it for multiple training examples with the experiments of its Figure 3.
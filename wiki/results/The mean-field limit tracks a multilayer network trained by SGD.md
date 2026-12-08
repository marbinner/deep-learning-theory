---
type: result
summary: For a multilayer network whose hidden widths grow together, the SGD trajectory stays close to a mean-field trajectory that solves a system of ODEs, with a quantitative bound in the smallest width and the step size.
rigor: proved
kind: theorem
provenance: published
source: "[[nguyen2023rigorous]]"
locator: "Theorem 15"
review: draft
---

Let a network have $L$ layers, hidden widths $m_1,\dots,m_{L-1}$ and output width one, and let it be trained by SGD with step size $\eta$. Construct the mean-field trajectory $W(t)$ from a neuronal embedding of the initialization as in Section 4.1 of the source. Under Assumptions 1 to 5 of the source, there are constants $q_1\in(0,1/2)$, $q_2\in(0,1/52)$ and $\chi$ such that, for every time horizon $T$ and every $\alpha>0$, there are $m_{\mathrm{th}}$ and $\eta_{\mathrm{th}}$ with the following property: for every

$$m_{\min}=\min_{1\leq l\leq L-1}m_l\geq m_{\mathrm{th}},\qquad m_{\max}=\max_{1\leq l\leq L}m_l ,$$

and every step size $\eta\in(0,\eta_{\mathrm{th}})$, the distance $\mathscr{D}_T$ between the network trajectory and the mean-field trajectory satisfies

$$\mathscr{D}_T\leq \chi\left(m_{\min}^{-q_1}+\eta^{q_1}\right)\sqrt{\log\left(\frac{m_{\max}^2}{\alpha}+\mathrm{e}\right)}$$

with probability at least

$$1-2\alpha-\chi L\,m_{\max}\,\mathrm{e}^{-\chi m_{\min}^{q_2}} .$$

> [!notation]
> - $T$ — the time horizon of the statement.
> - $\mathscr{D}_T$ — the distance between the network trajectory and the mean-field trajectory over $t\leq T$, as defined in Eq. (3) of the source.
> - $q$ — an exponent; $q_1$ is the exponent of the width and step-size terms and $q_2$ the exponent in the probability bound.
> - $\chi$ — the generic absolute constant of the source (written $K$ there); the exponents $q_1$ and $q_2$ are independent of the time horizon and the number of layers, while only the thresholds $m_{\mathrm{th}}$ and $\eta_{\mathrm{th}}$ depend on them.
> - $\alpha$ — the failure probability of the statement.

## Proof

In the source, Section 4. The proof couples the finite network to the mean-field trajectory through the neuronal embedding and applies concentration inequalities to the difference of the two trajectories.

## Remarks

The source writes the step size as `ε`, the smallest and largest widths as `n_min` and `n_max`, and the distance as `𝒟_T`. This note uses $\eta$ for the step size, because $\eta$ is the learning rate in the wiki's notation.

The limit here is not the Wasserstein gradient flow of the two-layer case: for a multilayer network the mean-field limit is a system of ODEs, one for each layer, and the neuronal embedding is the object that makes the widths of all layers grow together.
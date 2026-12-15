---
type: result
summary: For a multilayer network whose smallest hidden width is above a threshold, the SGD trajectory stays close to a mean-field trajectory that solves a system of ODEs, with a quantitative bound in the smallest width and the step size.
rigor: proved
kind: theorem
provenance: published
source: "[[nguyen2023rigorous]]"
locator: "Theorem 15"
assumes: ["[[Bounded Lipschitz learning-rate schedules]]", "[[Forward maps Lipschitz with linear growth]]", "[[Backward update maps bounded and Lipschitz]]", "[[Nearly independent sampling of the neurons of a layer]]", "[[Moments of the initial parameters grow like the square root of their order]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target]
review: draft
---

Let a network have $L$ layers, hidden widths $m_1,\dots,m_{L-1}$ and output width one. It is the generalized multilayer network of the source, whose forward maps take values in separable Hilbert spaces and of which the source's fully-connected and convolutional networks are the two examples it gives. The source draws one pair from the data distribution independently at every step and takes one step on its loss, at the step size $\eta$ that its Assumption 1 bounds: this is [[Stochastic gradient descent (definition)|SGD]] on a batch of one. Fix a family of initialization laws, and suppose the source's coupling procedure of Section 4.1 is carried out for it: the mean-field trajectory $W(t)$ is constructed from the neuronal embedding of the initialization that the procedure takes as given. Assume [[Bounded Lipschitz learning-rate schedules]] (Assumption 1 of the source), [[Forward maps Lipschitz with linear growth]] (Assumption 2), [[Backward update maps bounded and Lipschitz]] (Assumption 3), [[Nearly independent sampling of the neurons of a layer]] (Assumption 4) and [[Moments of the initial parameters grow like the square root of their order]] (Assumption 5) of the source. Then there are constants $q_1\in(0,1/2)$, $q_2\in(0,1/52)$ and $\chi$ such that, for every $\alpha>0$ and every time horizon $T$ that is a multiple of the step size, there are $m_{\mathrm{th}}$ and $\eta_{\mathrm{th}}$ with the following property: for every

$$m_{\min}=\min_{1\leq l\leq L-1}m_l\geq m_{\mathrm{th}},\qquad m_{\max}=\max_{1\leq l\leq L}m_l ,$$

and every step size $\eta\in(0,\eta_{\mathrm{th}})$, the distance $\mathscr{D}_T$ between the network trajectory and the mean-field trajectory satisfies

$$\mathscr{D}_T\leq \chi\left(m_{\min}^{-q_1}+\eta^{q_1}\right)\sqrt{\log\left(\frac{m_{\max}^2}{\alpha}+\mathrm{e}\right)}$$

with probability at least

$$1-2\alpha-\chi L\,m_{\max}\,\mathrm{e}^{-\chi m_{\min}^{q_2}} .$$

```quote
Theorem 15. Given a family $\mathsf{Init}$ of initialization laws and a tuple of positive integers $\left\{n_{1},...,n_{L}\right\}$ with $n_{L}=1$, perform the coupling procedure as described in Section 4.1. Under Assumptions 1-3, 5 and 4, there exist constants $c_{1}\in\left(0,0.5\right)$ and $c_{2}\in\left(0,1/52\right)$, such that for any $\delta>0$, $L\geq 1$ and $T\in\epsilon\mathbb{N}_{\geq 0}$, the following holds. [...] such that for any $n_{\min}\geq n^{*}$ and $\epsilon\in\left(0,\epsilon^{*}\right)$,

$$\mathbb{P}\bigg(\mathscr{D}_{T}\left(W,\mathbf{W}\right)\geq K\left(n_{\min}^{-c_{1}}+\epsilon^{c_{1}}\right)\sqrt{\log\left(\frac{1}{\delta}n_{\max}^{2}+e\right)}\bigg)\leq 2\delta+KLn_{\max}\exp\left(-Kn_{\min}^{c_{2}}\right).$$

Here $n_{\min}=\min_{1\leq j\leq L-1}n_{j}$ and $n_{\max}=\max_{1\leq j\leq L}n_{j}$.
```

> [!notation]
> - $T$ — the time horizon of the statement.
> - $\mathscr{D}_T$ — the distance between the network trajectory and the mean-field trajectory over $t\leq T$, as defined in Eq. (3) of the source.
> - $q$ — an exponent; $q_1$ is the exponent of the width and step-size terms and $q_2$ the exponent in the probability bound.
> - $\chi$ — the generic absolute constant of the source (written $K$ there); the exponents $q_1$ and $q_2$ are independent of the time horizon and the number of layers, while only the thresholds $m_{\mathrm{th}}$ and $\eta_{\mathrm{th}}$ depend on them.
> - $\alpha$ — the parameter inside the logarithm of the bound: it sets the size of the factor $\sqrt{\log\left(\frac{m_{\max}^2}{\alpha}+\mathrm{e}\right)}$. The probability bound is $1-2\alpha-\chi L\,m_{\max}\,\mathrm{e}^{-\chi m_{\min}^{q_2}}$, and the last term does not depend on $\alpha$.

## Proof

In the source, Section 4. The proof couples the finite network to the mean-field trajectory through the neuronal embedding and applies concentration inequalities to the difference of the two trajectories.

## Remarks

The source writes the step size as `ε`, the smallest and largest widths as `n_min` and `n_max`, and the distance as `𝒟_T`. This note uses $\eta$ for the step size, because $\eta$ is the learning rate in the wiki's notation.

The theorem presupposes a neuronal embedding of the family of initialization laws, as the coupling procedure of Section 4.1 of the source takes as given; the source says (Remark 14) that when the family contains more than one law and an embedding exists, the family must satisfy a consistency property: the law of any sub-collection of neurons equals the law of the smaller network it indexes.

The limit here is not the Wasserstein gradient flow of the two-layer case: for a multilayer network the mean-field limit is a system of ODEs, one for each layer, and the neuronal embedding is the object that lets networks of arbitrary widths be sampled from one non-evolving probability space, so the mean-field limit can be described for any number of neurons per layer.
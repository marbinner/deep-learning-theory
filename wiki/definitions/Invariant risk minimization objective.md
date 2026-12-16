---
type: definition
kind: procedure
summary: "The objective over a representation and classifier that minimizes environment risks subject to the classifier being optimal for the representation in every training environment, and its practical form."
axis: algorithm
source: "[[arjovsky2019invariant]]"
locator: "Section 3, Equations (IRM) and (IRMv1)"
review: draft
---

**Invariant risk minimization** selects a representation $\psi$ and a classifier $g$ of it, jointly making up an [[Invariant predictor|invariant predictor]], by solving the constrained problem

$$\min_{\psi,\, g} \sum_{e \in \mathcal{E}_{\mathrm{tr}}} R^e(g \circ \psi) \quad \text{subject to} \quad g \in \arg\min_{\bar g} R^e(\bar g \circ \psi) \quad \text{for every } e \in \mathcal{E}_{\mathrm{tr}},$$

where $\mathcal{E}_{\mathrm{tr}}$ is the set of training environments and $R^e$ is the risk under environment $e$. The practical version, IRMv1, replaces the constraint by a penalty with a fixed scalar classifier $w = 1$ and penalty strength $\lambda \ge 0$:

$$\min_{\psi} \sum_{e \in \mathcal{E}_{\mathrm{tr}}} R^e(\psi) + \lambda \sum_{e \in \mathcal{E}_{\mathrm{tr}}} \left\lVert \nabla_{w|w=1} R^e(w \cdot \psi) \right\rVert^2.$$

```quote
To discover these invariances from empirical data, we introduce Invariant Risk Minimization (IRM), a learning paradigm to estimate data representations eliciting invariant predictors $w\circ\Phi$ across multiple environments. To this end, recall that we have two goals in mind for the data representation $\Phi$: we want it to be useful to predict well, and elicit an invariant predictor across $\mathcal{E}_{\text{tr}}$. Mathematically, we phrase these goals as the constrained optimization problem:

$\displaystyle\min_{\begin{subarray}{c}\Phi:\mathcal{X}\to\mathcal{H}\\
w:\mathcal{H}\to\mathcal{Y}\end{subarray}}$ $\displaystyle\sum_{e\in{\mathcal{E}_{\text{tr}}}}R^{e}(w\circ\Phi)$ (IRM)

$\displaystyle\text{subject to}$ $\displaystyle w\in\argmin_{\bar{w}:\mathcal{H}\rightarrow\mathcal{Y}}R^{e}(\bar{w}\circ\Phi),\text{ for all \(e\in{\mathcal{E}_{\text{tr}}}\)}.$

This is a challenging, bi-leveled optimization problem, since each constraint calls an inner optimization routine. So, we instantiate (IRM) into the practical version:
$$\min_{\Phi:\mathcal{X}\rightarrow\mathcal{Y}}\sum_{e\in{\mathcal{E}_{\text{tr}}}}R^{e}(\Phi)+\lambda\cdot\|\nabla_{w|{w=1.0}}\,R^{e}(w\cdot\Phi)\|^{2},$$ (IRMv1)
where $\Phi$ becomes the entire invariant predictor, $w=1.0$ is a scalar and fixed “dummy” classifier, the gradient norm penalty is used to measure the optimality of the dummy classifier at each environment $e$, and $\lambda\in[0,\infty)$ is a regularizer balancing between predictive power (an ERM term), and the invariance of the predictor $1\cdot\Phi(x)$.
```

> [!notation]
> - $\mathcal{E}_{\mathrm{tr}}$ — the set of training environments.

## Remarks

- The source writes the representation as `\Phi` and the classifier as `w`; this note writes them $\psi$ and $g$, as in [[Invariant predictor]], and keeps $w$ for the fixed scalar classifier of the practical objective.
- In the constrained problem the classifier $g$ is required to be simultaneously optimal for the representation in every training environment; the practical objective relaxes this constraint into a squared gradient norm with respect to a fixed scalar classifier $w = 1$.
- The source's displayed equations (IRMv1), (5) and (6) write the gradient penalty for one environment $e$ without an explicit outer sum, while the text after (IRMv1) says the penalty is used at each environment $e$. This note writes the sum over the training environments explicitly; the quoted passage keeps the source's display as printed.
- The source writes the penalty strength as `\lambda`; this wiki writes it $\lambda$, the same symbol as the ridge and weight-decay penalty.
- The definition leaves the class of representations and the optimization method open. [[kamath2021invariant]] study the exact and scalar variants of this objective on population risks.

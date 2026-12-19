---
type: result
summary: In a wide network on two symmetric tasks under a strong weight-change penalty, the source's simplified theory gives short-term forgetting as twice the tasks' conflict, from their relevant-feature and rule similarities, not input overlap.
rigor: heuristic
provenance: published
source: "[[shan2024order]]"
locator: "Eq. (4), Section 3.1; SI Eqs. (29)-(30), Section 8.1.2"
assumes: ["[[Sequential training with a weight-change penalty]]", "[[Weight-change penalty taken to infinity in the Gibbs formulation]]"]
independent-of: [initialization, algorithm]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Continual learning theory]]"]
shows: ["[[Catastrophic forgetting]]"]
review: draft
---

Let the tasks arrive in the order $1,\dots,T$ and let the network be trained under [[Sequential training with a weight-change penalty]], in the infinite-width limit of a wide network with a readout shared across tasks, in the regime where the weight-change penalty is strong and the norm penalty small, and with the two tasks symmetric, their indices interchangeable in each term. Write $F_{2,1}$ for the forgetting on the training data of task 1 after learning task 2, and let $\gamma_{\mathrm{RF}}$ be the similarity of the two tasks' relevant features and $\gamma_{\mathrm{rule}}$ the similarity of the projections of their rule vectors on the shared feature subspace. Then, in the source's simplified theory, the short-term forgetting is twice the conflict of the two tasks,

$$F_{2,1}=2\bigl(\gamma_{\mathrm{RF}}-\gamma_{\mathrm{rule}}\bigr),$$

where the subscript on $\gamma$ names the similarity it measures — RF for the relevant features, rule for the task rules, feature for the inputs — a quantity built from the geometry of the feature space and of the tasks' rules and independent of the overlap $\gamma_{\mathrm{feature}}$ of their input feature subspaces. The conflict is small when the two tasks have large and close $\gamma_{\mathrm{RF}}$ and $\gamma_{\mathrm{rule}}$ (similar relevant features and similar rules), or when both are small (dissimilar relevant features and rules); it is large when the tasks share the relevant features but use different rules on them. The source checks the formula on target-distractor task sequences with parametrically controlled inputs and labels, and reports that it predicts the measured forgetting across that family and on benchmark sequences (Figures 3 and 4).

```quote
As expected from Eq. 4, $F_{2,1}$ is captured by the conflict (Fig. 3a) and is independent of $\gamma_{\text{feature}}$ (Fig. 3c, top panel). [...] In summary, the quantity $\gamma_{\text{RF}}-\gamma_{\text{rule}}$ provides a direct measure of short-term forgetting (Eq. 4), which we hereafter refer to as the “conflict” between two tasks.
```

> [!notation]
> - $F_{t,t'}$ — the loss of task $t'$ on its own training data under the predictor after task $t$; the source writes it `F_{t,t'}`. Here $F_{2,1}$ is the short-term forgetting after two tasks.
> - $\gamma$ — a similarity between two tasks, with an upright subscript naming what it measures: RF, rule or feature.
> - $\gamma_{\mathrm{RF}}$ — the relevant-feature (RF) similarity: how much the rule vectors of the two tasks project onto their shared input feature subspace; the source writes it `\gamma_{\text{RF}}`.
> - $\gamma_{\mathrm{rule}}$ — the rule similarity: the similarity between the two task rule vectors projected onto the shared input feature subspace; the source writes it `\gamma_{\text{rule}}`.
> - $\gamma_{\mathrm{feature}}$ — the degree of overlap between the two tasks' input feature subspaces, independent of the labels; the source writes it `\gamma_{\text{feature}}`.

## Proof

The proof is in the source's SI Section 8.1.2, by the replica method. In the infinite-width limit with a strong weight-change penalty the statistics of the input-output mapping are given by SI Eqs. (27)-(28), with the kernels replaced by the neural-network Gaussian process and neural tangent kernels; under the random-feature approximation and for two symmetric tasks this yields SI Eq. (29) for $F_{2,1}$, which SI Eq. (30) and the symmetry of the tasks rewrite as the displayed formula, with $\gamma_{\mathrm{RF}}$ and $\gamma_{\mathrm{rule}}$ as its two terms. The bound $\lvert\gamma_{\mathrm{rule}}\rvert\le\gamma_{\mathrm{RF}}$ follows from Cauchy-Schwarz (SI Eq. (31)).

## Remarks

- The result is a calculation in the Gibbs formulation of continual learning: the weights are sampled from the cost of [[Sequential training with a weight-change penalty]], the theory is exact in the infinite-width limit, and the simplified version quoted in the main text assumes the hidden-layer weights fixed at their initialization and the strong-penalty regime. The source itself calls the simplified version "naively simplified", reproducing the key qualitative behaviors of the full theory (Figure 8). (The paper's SI cross-references number the SI sections "8.8.1"/"8.8.1.1" while the rendered headings read 8.1/8.1.1; the headings are used here and in the locators.)
- The independence from $\gamma_{\mathrm{feature}}$ is a statement about the model: task-relation metrics that measure only the input features do not predict forgetting in it; what matters is the interaction between the task rules and the input features (Section 3.3 of the source).
- The source reports that depth lowers the conflict and with it $F_{2,1}$, while the time constant of long-term forgetting grows with depth, so the long-time forgetting can behave non-monotonically in depth (Sections 3.4-3.5).
- The formula is for two tasks with a shared readout; the multi-head case has its own order parameter $\gamma_{\mathrm{sim}}$ and a phase transition in the task load (Section 4 of the source), and the source names weight-specific penalties and task ordering as future directions (Section 5).

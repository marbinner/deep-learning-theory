---
type: result
summary: For a symmetric loss obeying the triangle inequality, target error is bounded by best target error, source loss against the best source hypothesis, discrepancy, and cross-domain loss.
rigor: proved
kind: theorem
provenance: published
source: "[[mansour2009domain]]"
locator: "Theorem 8"
assumes: ["[[Hypothesis class]]", "[[Symmetric loss obeying the triangle inequality]]"]
independent-of: [initialization, algorithm, regime]
uses: ["[[Discrepancy distance]]", "[[Population risk]]"]
quantity: ["[[Population risk]]"]
models: []
architectures: []
review: draft
---

Let $\mathcal{D}_0$ and $\mathcal{D}_1$ be probability distributions over an input space $\mathcal{X}$ with a label set $\mathcal{Y}$; each domain is a distribution together with a labeling function from $\mathcal{X}$ to $\mathcal{Y}$. Let $\mathcal{F}$ be a hypothesis class of functions from $\mathcal{X}$ to $\mathcal{Y}$, and let $\ell$ obey [[Symmetric loss obeying the triangle inequality]]. Write $R_0(h)$ and $R_1(h)$ for the expected loss of $h$ against the source and target labeling functions, and write $R_0(h, h') = \mathbb{E}_{x \sim \mathcal{D}_0}\ell(h(x), h'(x))$ and $R_1(h, h') = \mathbb{E}_{x \sim \mathcal{D}_1}\ell(h(x), h'(x))$ for the expected loss between two hypotheses. Let $h_0^\star \in \arg\min_{h \in \mathcal{F}} R_0(h)$ and $h_1^\star \in \arg\min_{h \in \mathcal{F}} R_1(h)$ be best hypotheses on the two domains. Then every $h \in \mathcal{F}$ satisfies

$$R_1(h) \le R_1(h_1^\star) + R_0(h, h_0^\star) + \operatorname{disc}_{\ell}(\mathcal{D}_1, \mathcal{D}_0) + \min\bigl\{ R_0(h_0^\star, h_1^\star), \; R_1(h_0^\star, h_1^\star) \bigr\}.$$

```quote
Assume that the loss function $L$ is symmetric and obeys the triangle
inequality. Then, for any hypothesis $h\in H$, the following holds

$${\cal L}_{P}(h,f_{P})\leq {\cal L}_{P}(h_{P}^{*},f_{P})+{\cal L}_{Q}(h,h_{Q}^{*})+\mathrm{disc}_{L}(P,Q)\\
+\min\{{\cal L}_{Q}(h_{Q}^{*},h_{P}^{*}),{\cal L}_{P}(h_{Q}^{*},h_{P}^{*})\}.$$
```

## Proof

In the source (proof of Theorem 8), fix $h \in \mathcal{F}$. By the triangle inequality and the discrepancy definition, one chain is

$$R_1(h) \le R_1(h, h_0^\star) + R_1(h_0^\star, h_1^\star) + R_1(h_1^\star) \le R_0(h, h_0^\star) + \operatorname{disc}_\ell(\mathcal{D}_1, \mathcal{D}_0) + R_1(h_0^\star, h_1^\star) + R_1(h_1^\star).$$

The second chain uses $h_1^\star$ in the first triangle step and $h_0^\star$ in the discrepancy step,

$$R_1(h) \le R_1(h, h_1^\star) + R_1(h_1^\star) \le R_0(h, h_1^\star) + \operatorname{disc}_\ell(\mathcal{D}_1, \mathcal{D}_0) + R_1(h_1^\star) \le R_0(h, h_0^\star) + R_0(h_0^\star, h_1^\star) + \operatorname{disc}_\ell(\mathcal{D}_1, \mathcal{D}_0) + R_1(h_1^\star).$$

The source takes the smaller of the two bounds, which replaces the last cross term by the minimum of $R_0(h_0^\star, h_1^\star)$ and $R_1(h_0^\star, h_1^\star)$.

## Remarks

- The source writes the source and target distributions as `Q` and `P`, their risks as `L_Q` and `L_P`, the labeling functions as `f_Q, f_P`, the best hypotheses as `h_Q^*, h_P^*`, and the discrepancy as `disc_L(P, Q)`; this note writes the distributions as $\mathcal{D}_0, \mathcal{D}_1$, the risks as $R_0, R_1$, the best hypotheses as $h_0^\star, h_1^\star$, and the discrepancy as $\operatorname{disc}_\ell(\mathcal{D}_1, \mathcal{D}_0)$.
- The source compares this bound with the main adaptation bound of Ben-David et al. (2007) and Blitzer et al. (2008), which has the same discrepancy term for 0-1 classification but adds the source error of $h$ rather than its loss against the best source hypothesis.

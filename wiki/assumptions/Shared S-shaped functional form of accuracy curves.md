---
type: assumption
summary: Training accuracy and validation accuracy are both well approximated by the same S-shaped function up to scaling and translation.
axis: trajectory
source: "[[miller2024sharpness]]"
locator: "Section 2, Assumption 1"
review: draft
---

The source assumes that both the training accuracy curve and the validation (generalization) accuracy curve are well approximated by the same S-shaped functional form up to vertical and horizontal scaling and translation. It observes empirically that the assumption holds in its linear student-teacher setting and in its concealed-parity MLP.

```quote
We assume that both $\mathcal{A}_{\mathrm{tr}}$ and $\mathcal{A}_{\mathrm{gen}}$ are well-approximated by the same (S-shaped) functional form $f(x)$ up to scaling and translation

$$\mathcal{A}_{\mathrm{tr}/\mathrm{gen}}(t)=a_{\mathrm{tr}/\mathrm{gen}}f\left(s_{\mathrm{tr}/\mathrm{gen}}[t-t^{*}_{\mathrm{tr}/\mathrm{gen}}]+\theta\right)+b_{\mathrm{tr/gen}},$$

(1)
```

## Remarks

- The source notes that this comparison is principled when the initial training jump is not immediate; it is the assumption under which the jump time and the width parameter of a fitted curve are read as measures of the transition.

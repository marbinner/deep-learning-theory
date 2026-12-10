---
type: assumption
summary: The labels are the votes of a teacher committee machine of K hidden units on Gaussian inputs, the weights drawn i.i.d. from a known prior, with no label noise.
axis: target
source: "[[aubin2019committee]]"
locator: "Section 2, Eq. (1)"
models: ["[[Committee machine]]"]
review: draft
---

The labels are the values of a teacher [[Committee machine (definition)|committee machine]]: on each training input $x_i$ the label is

$$y_i = \mathrm{sign}\Big( \sum_{l=1}^{K} \mathrm{sign}\big(w_l^{\star\top} x_i\big) \Big),$$

where $w_1^\star, \dots, w_K^\star$ are the $K$ teacher weight vectors, drawn i.i.d. from a known prior $P_0$ on $\mathbb{R}^d$, and the inputs are [[isotropic Gaussian covariates|isotropic Gaussian]]. There is no label noise: the label is the committee's output, and in the noiseless case the regularizing noise of the source's general model is zero. The student is told the number of hidden units $K$ and the prior $P_0$, and knows neither the teacher weights.

> [!notation]
> - $w_l^\star$ — the weight vector of hidden unit $l$ of the teacher committee machine.
> - $P_0$ — the prior from which the teacher's weight vectors are drawn i.i.d.; the student knows it.

```quote
We concentrate here on the teacher-student scenario: The teacher generates i.i.d. data samples with i.i.d. standard Gaussian coordinates $X_{\mu i}\sim\mathcal{N}(0,1)$, then she/he generates the associated labels $Y_{\mu}$ using a committee machine as in (1), with i.i.d. weights $W_{il}^{*}$ unknown to the student (in the proof section we will consider the more general case of a distribution for the weights of the form $\prod_{i=1}^{n}P_{0}(\{W_{il}^{*}\}_{l=1}^{K})$, but in practice we consider the fully separable case). The student is then given the $m$ input-output pairs $(X_{\mu},Y_{\mu})_{\mu=1}^{m}$ and knows the distribution $P_{0}$ used to generate $W_{il}^{*}$.
```

## Remarks

- The student knows the architecture and the prior, and knows neither the teacher weights nor any other parameter of the problem: this is the target half of the [[bayes-optimal setting]]. A statement under this condition says what a learner that is told the distribution of the answer can reach.
- The prior may be bounded or Gaussian; the proof of [[aubin2019committee]] takes a bounded-support prior, and their Remark 3.2 relaxes it to the existence of the second moment. Both cases they compute put the weights of the teacher and the student alike on a Gaussian prior, or on the binary (Rademacher) prior (Figure 2).
- The source's general model allows an extra noise variable in the output and a regularizing Gaussian noise added for the proof; the committee machine of Eq. (1) has neither, and the noiseless case is recovered as a limit (Remark 3.2).
- The condition names the target only: the inputs being Gaussian is [[isotropic Gaussian covariates]], on the data, and the student being a committee machine of the same size is the architecture of the model system page.

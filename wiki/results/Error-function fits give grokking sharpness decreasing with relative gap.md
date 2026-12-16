---
type: result
summary: Fitting error functions to training and validation accuracy curves, both relative and absolute sharpness decrease with relative grokking gap in a linear teacher-student model and a two-layer parity MLP.
rigor: empirical
provenance: published
source: "[[miller2024sharpness]]"
locator: "Abstract; Sections 2, 3.1 and 3.2; Section 4"
assumes: ["[[Shared S-shaped functional form of accuracy curves]]", "[[Error-function approximation of accuracy curves]]"]
models: ["[[Teacher-student setup]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [initialization]
shows: ["[[Grokking]]"]
about: ["[[Grokking]]"]
review: draft
---

> [!notation]
> - $t^\star$ — the fitted jump time of an accuracy curve, with subscripts tr and gen for the training and validation curves.
> - $g$ — the relative grokking gap $(t^\star_{\mathrm{gen}}-t^\star_{\mathrm{tr}})/t^\star_{\mathrm{tr}}$.
> - $R_{\mathrm{rel}}$, $R_{\mathrm{abs}}$ — the relative and absolute sharpness of the validation jump.
> - $\mathcal{A}$ — an accuracy curve fitted by an error function, with subscripts tr and gen.
> - $\mathrm{Erf}$ — the error function.
> - $a$, $c$ — the amplitude and offset of the error-function fit; the source writes the offset `b`.
> - $s$ — the width parameter of the fitted error function.
> - $N$ — the number of training samples in the linear student–teacher setup.
> - $\varepsilon$ — the classification threshold on the squared loss.

Under the assumption that the training and validation accuracy curves have the same S-shaped form, the source fits both to an error function and reads their jump times $t^\star_{\mathrm{tr}}$ and $t^\star_{\mathrm{gen}}$ and their widths from the fits. It defines the relative grokking gap $g=(t^\star_{\mathrm{gen}}-t^\star_{\mathrm{tr}})/t^\star_{\mathrm{tr}}$ and two sharpness measures, the ratio $R_{\mathrm{rel}}$ of the validation width to the training width and the maximum gradient $R_{\mathrm{abs}}$ of the validation curve. In the linear student–teacher setting of Levi et al. under isotropic Gaussian inputs, [[Squared loss|squared loss]] and gradient descent, and in a [[Multilayer perceptron|two-layer MLP]] trained to predict parity with spurious Bernoulli input dimensions, the source reports that both sharpness measures decrease as $g$ increases.

```quote
We report trends between $m$ and our sharpness measures in two settings. The first setting is the linear student teacher setup of Levi et al. (2023) which we investigate in Section 3.1. The second setting is the concealed parity prediction problem introduced by Miller et al. (2023) which is dealt with in Section 3.2. [...] In experimental settings we found that both appeared to decrease with relative grokking gap.
```

## Method

The accuracy curves are fitted by

$$\mathcal{A}_{\mathrm{tr}/\mathrm{gen}}(t)=a\,\mathrm{Erf}\left(s_{\mathrm{tr}/\mathrm{gen}}(t-t^\star_{\mathrm{tr}/\mathrm{gen}})\right)+c,$$

with the vertical range fixed by the baseline and final accuracy and the fit taken over the linear region around the jump. In the linear setting the student and teacher are linear, the student is trained by gradient descent on squared loss, the source takes $d_{\mathrm{in}},N\to\infty$ with the ratio $\lambda=d_{\mathrm{in}}/N$ fixed and reports the gradient-flow limit at learning-rate parameter $0.01$, the ratio is varied from $1.003$ to $1.1$, and the width of the training and validation jumps is computed from the exact loss trajectories. In the parity setting, the input has additional independent Bernoulli$(1/2)$ coordinates and their number is varied to change the relative gap. The source plots the two sharpness measures against $g$ and reports a decreasing relation in each setting (Figures 1 and 2, with log-log fits in Appendix B).

## Remarks

- The sharpness and relative gap are extracted from fits to the whole training and validation accuracy curves, so the measurement is not available before interpolation and the procedure requires a complete trajectory. The paper does not test whether these measures predict grokking or its delay on a new task.
- The source says the exact setting of the linear teacher–student model is the one of Levi et al. (2023), takes the ratio $d_{\mathrm{in}}/N$ toward one, and uses $\varepsilon=10^{-10}$ as the classification threshold; the paper gives no optimizer details for the parity MLP beyond referring to Miller et al. (2023).
- The proposed explanation in the MLP is a trade-off between data fit and complexity; the authors call it a sketch and note that the linear setting has no regularisation, so the same explanation cannot apply directly to both settings.

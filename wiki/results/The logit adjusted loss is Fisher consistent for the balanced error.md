---
type: result
summary: The pairwise margin loss with weights proportional to the inverse class frequencies and margins the log-ratio of the frequencies minimizes the expected loss at a scorer whose argmax minimizes the balanced error.
rigor: proved
kind: theorem
provenance: published
source: "[[menon2021longtail]]"
locator: "Theorem 1, Section 5.2"
about: ["[[Learning under class imbalance]]"]
uses: ["[[Cross-entropy loss]]"]
assumes: ["[[Measurable scorers on a skewed label distribution]]"]
review: draft
---

Let the training labels have frequencies $\pi_1, \ldots, \pi_C$ over $C$ classes, and let the model give a score $\hat y_k$ to class $k$ of an input. The **pairwise margin loss** with label weights $\alpha_y > 0$ and pairwise margins $\Delta_{yy'}$ is

$$\ell_{\mathrm{P}}(y, \hat y) = \alpha_y \log\Big[1 + \sum_{y' \ne y} \exp\big(\Delta_{yy'} + \hat y_{y'} - \hat y_y\big)\Big].$$

Then for any positive vector $\delta = (\delta_1, \ldots, \delta_C)$, the pairwise margin loss with

$$\alpha_y = \frac{\delta_y}{\mathrm{f}_y}, \qquad \Delta_{yy'} = \log\frac{\delta_{y'}}{\delta_y}$$

is Fisher consistent for the [[Balanced error (definition)|balanced error]]: a minimizer of the expected loss, over all measurable scorers, has an argmax that is a minimizer of the balanced error. Taking $\delta_y = \mathrm{f}_y$ gives $\alpha_y = 1$ and $\Delta_{yy'} = \log(\mathrm{f}_{y'}/\mathrm{f}_y)$, which is the [[Logit-adjusted cross-entropy (definition)|logit adjusted cross-entropy]] of [[menon2021longtail]]; taking $\delta_y = 1$ gives $\alpha_y = 1/\mathrm{f}_y$ and zero margins, the class-balanced loss, which the theorem recovers as consistent. The theorem is a sufficient condition: it does not say that other choices of $\alpha$ and $\Delta$ are inconsistent.

```quote
For any $\delta\in\mathbb{R}_{+}^{L}$, the pairwise loss in (11) is Fisher consistent with weights and margins $\displaystyle\alpha_{y}$ $\displaystyle={\delta_{y}}/{\pi_{y}}\qquad\Delta_{yy^{\prime}}=\log\big({\delta_{y^{\prime}}}/{\delta_{y}}\big).$ [...] Observe that when $\delta_{y}=\pi_{y}$, we immediately deduce that the logit-adjusted loss of (10) is consistent.
```

> [!notation]
> - $\ell_{\mathrm{P}}$ — the pairwise margin loss on one example with label $y$ and scores $\hat y$, with margins $\Delta_{yy'}$; the source writes it `$\ell(y,f(x))$`.
> - $\alpha_y$ — the weight the pairwise margin loss gives to the example of label $y$; the source writes it `$\alpha_{y}$`.
> - $\Delta_{yy'}$ — the desired gap between the scores of classes $y'$ and $y$ that the loss demands of a minimizer; the source writes it `$\Delta_{yy^{\prime}}$`.
> - $\mathrm{f}_y$ — the frequency of class $y$ in the training labels; the source writes it `$\pi_{y}$`, a letter this wiki gives to the ratio of the circumference of a circle to its diameter.
> - $\delta$ — a vector of positive constants that parametrizes the consistent family; the source writes it `$\delta$`.

## Proof

The source proves it in its Appendix A: under the stated weights and margins, the expected loss is that of the standard softmax cross-entropy on a distribution whose base rates are proportional to $\mathrm{f}_y \alpha_y$, so its minimizer scores class $y$ as $\log(\eta_y(x)/\delta_y)$ with $\eta_y(x) = \mathbb{P}(y \mid x)$, whose argmax is $\arg\max_y \eta_y(x)/\mathrm{f}_y$, the Bayes-optimal prediction for the balanced error.

## Remarks

- Fisher consistency says the minimizer of the expected loss ranks classes correctly for the balanced error; it says nothing about what an optimizer finds in finite samples or in a network. The source's binary analysis (its Appendix B.1) adds a necessary and sufficient condition there, which rules out other choices; the multiclass theorem above is only sufficient.
- The theorem is stated for the loss minimized over all measurable scorers; the bound the source quotes for the adaptive margin loss (Cao et al., 2019, Theorem 2) assumes separable binary training data, while the inconsistency of that loss with respect to the balanced error concerns the more general non-separable multiclass case (Section 5.3).
- The source writes the frequencies `$\pi$`, the number of classes `$L$` and the scores `$f(x)$`; this wiki writes them $\mathrm{f}_y$, $C$ and $\hat y$, following [[Cross-entropy loss]], and declares $\ell_{\mathrm{P}}$, $\alpha_y$, $\Delta_{yy'}$ and $\delta$ here.
- In [[menon2021longtail]]'s experiments (its Section 6.1), the loss with $\delta_y = \mathrm{f}_y$ tracks the Bayes-optimal balanced error on a synthetic binary task, while the adaptive-margin loss of Cao et al. (2019) and the equalised loss of Tan et al. (2020), whose margins look only at one of the two labels, do not.

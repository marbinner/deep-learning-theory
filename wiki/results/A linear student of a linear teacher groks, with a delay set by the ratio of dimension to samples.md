---
type: result
summary: Under gradient flow on Gaussian inputs, a linear student fits the training set before it generalizes by a thresholded accuracy, with a delay that diverges as the dimension approaches the sample size.
rigor: heuristic
provenance: published
source: "[[levi2023grokking]]"
locator: "Section 3.1, Equations 4 to 12, Figure 1; Appendix B"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Noiseless linear target]]", "[[Linear predictor]]", "[[Squared loss]]", "[[No explicit regularization]]", "[[Gradient flow (definition)]]", "[[Proportional growth of the sample and the input dimension]]", "[[Gaussian initialization of the weights of a single-layer network]]"]
models: ["[[Linear regression]]", "[[Teacher-student setup]]"]
shows: ["[[Grokking]]"]
supports: ["[[The grokking jump can be an artifact of thresholding two losses that decay together]]"]
about: ["[[Grokking]]"]
review: draft
---

A linear student with one output is trained by gradient flow on noiseless labels of a linear teacher. The $n$ inputs are standard Gaussian vectors in dimension $d$. The weights of student and teacher are drawn independently from a centred Gaussian distribution with variance $1/(2d)$, so that the squared distance between the two weight vectors is one on average. A point counts as correct if its squared error is below a threshold $\varepsilon$, and the accuracy is the share of correct points. Let $r = d/n$ be fixed with $r < 1$ while $n$ and $d$ grow. At late times, $\eta t \gg \sqrt r$, the training risk $\hat R$ and the population risk $R$, both mean squared errors without a factor of one half, satisfy

$$\hat R \simeq \frac{\mathrm{e}^{-4\eta(1-\sqrt r)^2 t}}{16\sqrt{\pi}\, r^{3/4}(\eta t)^{3/2}}, \qquad R \simeq \frac{\hat R}{(1-\sqrt r)^{2}} .$$

Each accuracy reaches about 95 per cent when its loss falls to $\varepsilon/4$. In the limit of a small threshold, the test accuracy gets there later than the training accuracy by

$$\Delta t \simeq \frac{1}{2\eta(1-\sqrt r)^2}\,\log\frac{1}{1-\sqrt r} .$$

The delay goes to zero as $r \to 0$ and diverges as $r \to 1$. For $r > 1$ the population risk does not go to zero, because the flow never moves the part of the error that the training inputs do not see.

> [!notation]
> - $r$ — the ratio $d/n$ of input dimension to training samples. The source writes it `λ`.
> - $\varepsilon$ — the threshold on the squared error below which a point counts as correct.
> - $\Delta t$ — the time between the moments at which training and test accuracy reach about 95 per cent.
> - $\nu$ — an eigenvalue of the covariance matrix of the training inputs.

```quote
In this framework, grokking is simply the phenomenon in which $\mathcal{L}_{\mathrm{tr}}$ drops below $\epsilon$ before $\mathcal{L}_{\mathrm{gen}}$ does. [...] We define grokking time as the time difference between the training and generalization accuracies reaching $\operatorname{Erf}(\sqrt{2})\approx 95\%$, obtained when each loss satisfies $\mathcal{L}(t^{*})=\epsilon/4$. [...] Eq. 12 indicates that the maximal grokking time difference occurs near $\lambda\simeq 1$, where the grokking time diverges quadratically [...] On the other hand, it vanishes for $\lambda\simeq 0$, which means $N_{\mathrm{tr}}\gg d_{\mathrm{in}}$ and $\Sigma_{\mathrm{tr}}$ approaches the identity, as expected.
```

## Derivation

The difference between student and teacher weights obeys a linear equation whose matrix is the training covariance. Its component along an eigenvector with eigenvalue $\nu$ decays as $\mathrm{e}^{-2\eta\nu t}$. The authors approximate the initial components along all eigenvectors as equal, and replace the sum over eigenvalues by an average over the [[Marchenko-Pastur distribution]]. The population risk is then the average of $\mathrm{e}^{-4\eta\nu t}$, and the training risk is the average of $\nu\,\mathrm{e}^{-4\eta\nu t}$. The training risk has a closed form (Equation 9), which the authors expand for late times. The time derivative of the population risk is $-4\eta \hat R$, so integrating the training risk gives the population risk (Appendix B). Both decay at the rate set by the smallest eigenvalues, near $(1-\sqrt r)^2$, and their ratio becomes constant.

The error on a point is Gaussian with a variance equal to the loss, so each accuracy is an explicit function of its loss and of $\varepsilon$. Solving for the two times at which the losses equal $\varepsilon/4$, and expanding for small $\varepsilon$, gives $\Delta t$ (Appendix B).

The steps are approximations without error bounds. The authors compare the loss and accuracy curves with gradient descent at $d = 1000$, learning rate $0.01$, threshold $10^{-3}$ and ratios $0.1$, $0.9$ and $1.5$, and find agreement without fitted parameters. They compare the formula for the delay with numerical solutions of their own expressions.

## Remarks

- The delay is in the thresholded accuracy. The two losses fall together, and at late times their ratio is constant. The authors conclude that the jump marks no qualitative change in the network (Section 3.1.4).
- The formula for the delay does not contain $\varepsilon$, but it is only the limit of a very small threshold. This wiki's reading of the next term (Equation 26): it is negative and shrinks only like $1/\log(1/\varepsilon)$, so at a finite threshold the delay is shorter than the formula says, and it grows as the threshold falls. The right panel of Figure 1 has one curve for each threshold.
- A larger initial weight of the student multiplies both losses by the same factor, which has the same effect as a smaller threshold (Section 3.1.3).
- The setting has no weight decay, no adaptive optimizer and no hidden layer, so none of them is needed for a delay of this kind.
- This wiki's reading: student and teacher have weights of the same expected norm, so for $r < 1$ the student ends with about the norm it started with. The paper reports no norms, so this is not listed as evidence on [[Grokking comes from a weight norm that starts too high and has to fall to a critical value]].
- The source writes the learning rate as `η_0` in the limit of gradient flow.

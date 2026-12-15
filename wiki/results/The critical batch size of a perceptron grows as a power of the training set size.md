---
type: result
summary: In a perceptron on separable data trained to zero hinge loss by SGD at a constant learning rate, the critical batch size grows as a power of the training set size, with an exponent set by the density of points near the boundary.
rigor: heuristic
provenance: published
source: "[[sclocchi2024regimes]]"
locator: "Section 1 and Section 2, Equations 8, 11 and 14"
about: "[[Critical batch size]]"
models: ["[[Perceptron]]"]
architectures: []
assumes: ["[[Linearly separable data]]", "[[Hinge loss]]", "[[Stochastic gradient descent (definition)]]", "[[Constant learning rate]]", "[[The batch is much smaller than the training set]]", "[[Zero initialization]]"]
review: draft
---

A [[Perceptron|perceptron]] $f(x; w) = w^\top x / \sqrt{d}$ on inputs in $\mathbb{R}^d$ with $d \gg 1$ is trained by [[Stochastic gradient descent (definition)|SGD]] on the mean [[Hinge loss]] with margin $\kappa > 0$, at a constant learning rate, from $w_0 = 0$, until every training example has zero loss. The informative coordinate $x_1$ of an example has density proportional to $|x_1|^\chi \exp(-x_1^2/2)$ with $\chi > -1$, the other $d-1$ coordinates are standard Gaussian, and the label is $\operatorname{sign}(x_1)$, so that the data are [[Linearly separable data|linearly separable]]. Let $T = \eta / B$ be the learning rate over the batch size, $\hat t$ the time at which the online description of the run fails, and $\gamma$ the exponent $1/(1+\chi)$. In the limit of small batches the trajectory follows a stochastic differential equation whose drift the SGD noise enters only through $T$, and its asymptotic solution gives

$$\lVert w_\perp^t \rVert \propto T \sqrt{d}, \qquad w_1^t \sim T \sqrt{d} \left( \frac{t}{Td} \right)^{1/(3+\chi)},$$

with $w_1^t$ the component of the weights along the informative direction $e_1$ and $w_\perp^t$ the rest. At $\hat t$ the fraction of unfitted examples reaches the order of $d/P$, where $P$ is the number of training examples, and from then on

$$\hat t \sim T P^{q}, \qquad \lVert w^{\hat t} \rVert \sim w_1^{\hat t} \sim T P^{\gamma}.$$

The first step of SGD moves the informative coordinate by an amount of order $\eta$ whatever the batch size, while in the small-batch regime the alignment reached at the end of training is of order $(\eta/B) P^\gamma$. Equating the two, the source gets the batch size above which the alignment no longer depends on $T$ and is set by the learning rate alone,

$$B^\star \sim P^{\gamma} = P^{1/(1+\chi)},$$

so that the critical batch size grows as a power of the number of training examples, with an exponent that decreases as $\chi$ increases: a smaller $\chi$ means more examples near the decision boundary, a lower signal-to-noise ratio in the gradients, and a larger critical batch size. The source adds that in its setting increasing the noise scale by a factor $c$ is the substitution $T \to c T$, which turns the relation into $B^\star \sim c P^\gamma$.

```quote
Therefore, we can estimate the scale of the critical batch-size $B^{*}$ by comparing the first step $w_{1}^{\eta}\propto\eta$ with the final value $w_{1}^{{t^{*}}}\sim\frac{\eta}{B}P^{\gamma}$ in the noise-dominated regime. [...] The condition $w_{1}^{\eta}\sim w_{1}^{{t^{*}}}$, that is $\eta\sim\frac{\eta}{B^{*}}P^{\gamma}$ gives: $B^{*}\sim P^{\gamma}$, (14) with $\gamma=\frac{1}{1+\chi}$ depending on the data distribution. The relationship of Eq. 14 is well verified from the empirical data of Fig. 4-(a).
```

> [!notation]
> - $w_1$ — the component of the weight vector along the informative direction $e_1$; the source writes it `$w_1^t$`.
> - $w_\perp$ — the part of the weight vector along the remaining coordinates; $\lVert w_\perp \rVert$ its norm, inflated by the SGD noise.
> - $e_1$ — the informative direction of the input space, the coordinate on which the label depends.
> - $\operatorname{sign}$ — the sign of a number.
> - $T$ — the SGD temperature: the learning rate over the batch size, $T = \eta / B$.
> - $P$ — the number of training examples; the wiki writes $n$ for the number of training examples.
> - $\chi$ — the exponent of the density of the informative coordinate near the decision boundary, proportional to $|x_1|^\chi \exp(-x_1^2/2)$; smaller $\chi$ means more points near the boundary and a harder problem.
> - $\gamma$ — the exponent $1/(1+\chi)$ of the growth of the critical batch size with the number of training examples; the wiki uses the same letter for a learning rate schedule and for the noise scale of an SGD trajectory, and neither appears here.
> - $c$ — the factor by which the noise scale is multiplied in the last step above; the source writes it `$\sigma$`, which the wiki reserves for a standard deviation.
> - $\kappa$ — the margin of the hinge loss.
> - $\hat t$ — the time at which the finite training set breaks the online description of the run; $t^\star$ the time at which the training loss reaches zero.
> - $\rho$ — the density of the informative coordinate $x_1$ of an example.
> - $q$ — the exponent of the time $\hat t$ at which the online description of the run fails; the source writes `$b$`, with $q = 1 + 2/(1+\chi)$ (Equation 11), which the wiki writes $q$ because `$b$` stands for a batch size elsewhere in the wiki.

## Remarks

- The result is a derivation in the noise-dominated regime, checked against simulations: the online stochastic differential equation of Section 1.2 replaces the empirical gradient and its covariance by their population averages, and the source estimates the time beyond which that description fails from a central limit argument (SI Appendix 5), confirmed empirically.
- The regime the statement describes is $T \gg \kappa$: for $T \ll \kappa$ the margin, and not the SGD noise, decides which examples can be fitted, the final size of $w_\perp$ no longer depends on $T$, and the source identifies the boundary as one proportional to $\kappa$ (Section 1.3, Equation 13).
- The source states its analysis for a perceptron, whose function class is linear; the wiki's architecture pages are of networks and of transformers, and no page of an architecture is a linear predictor, so the note records no architecture. The model system it names, [[Perceptron]], carries the function class.
- The derivation is for a perceptron and for SGD at a constant learning rate, in the small-batch limit $B \ll P$ in which the online description holds. The source states that its analysis does not consider momentum, adaptive learning rates or weight decay, and leaves the extension to them to future work (Section 2.2).
- The source fixes the initialization: the weights are trained "starting from the initialization `w^0 = 0`" (Section 1.1, the source's `$\mathbf{w}^{0}=\mathbf{0}$`), so the result is stated at zero initialization, which the note lists under `assumes` and not under `independent-of`.
- The data are a teacher-student model: the labels are $\operatorname{sign}(x_1)$, the first coordinate being the teacher direction $e_1$ (Section 1.1), and $w_1$ is the overlap between the student and the teacher (Section 1.2.1). The exponent $\chi$ is a property of this data model, not of a measured dataset, so the statement is about a perceptron on this separable data model and not on any separable data.
- The relation is not derived from a tradeoff between examples and steps as in [[A batch size schedule is optimal when the batch is proportional to the square root of the noise scale]]: here $B^{\star}$ is the batch size above which the first step, and not the noise-driven growth of the alignment, fixes the end of training. The source reads it as consistent with the critical batch size being inversely proportional to the signal-to-noise ratio of the loss gradients across training samples, as proposed by [[mccandlish2018empirical]] (Section 2), and it says of its own derivation that it estimates the scale of $B^{\star}$ by comparing the first step of SGD with the final value of the alignment in the noise-dominated regime.
- The source measures the same power law on deep networks: a five-layer GELU network on parity MNIST, where rescaling the batch size by $P^{-0.2}$ aligns the cross-overs and indicates $B^\star \sim P^{0.2}$ (Section 3.1 and Figure 4-(b)), and a MobileNet on CIFAR-10 at a small margin $\kappa = 2^{-15}$, where the same measurement suggests $B^\star \sim P^{0.4}$ (Figure S8-(a) of the SI Appendix). Those measurements are not part of the statement above, which is about the perceptron.
- At a large learning rate and a batch larger than $P^{2/(1+\chi)}$ and $\chi \ge 1$, one step can fit the whole training set and the dynamics stop after it (Section 2.1).
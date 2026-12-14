---
type: result
summary: Under a sufficiently large noise-to-sample-size ratio, the test loss in the width of a ridge-fitted two-layer linear network rises a last time, so optimal generalization is at intermediate widths; it is a variance effect.
rigor: proved
kind: theorem
provenance: published
source: "[[xue2024final]]"
locator: "Section 3.1, Theorem 3.1"
assumes: ["[[Gaussian inputs with the covariance scaled by the input dimension]]", "[[Gaussian label noise]]", "[[Squared loss]]", "[[The ridge penalty grows with the number of samples]]", "[[The noise variance is proportional to the number of samples per dimension]]", "[[Number of samples much larger than the input dimension]]", "[[Random features model (definition)]]"]
independent-of: [initialization, algorithm]
shows: ["[[Double descent]]"]
about: ["[[Double descent]]"]
models: ["[[Random features model]]"]
review: draft
---

For a two-layer linear network with a random first layer and a second layer fitted by ridge regression on inputs drawn from $\mathcal{N}(0, I_d/d)$, under [[Gaussian label noise]] whose variance is large relative to the sample size, the test loss traced in the width of the network does not descend a last time: after the peak of [[double descent]] it rises again, and its minimum sits at an intermediate width. The final ascent is a variance effect. The noise-dependent part of the variance of the test loss grows with the width and scales with the noise-to-sample-size ratio $\kappa = \sigma^2/(n/d)$, which turns the unimodal variance of the clean part of the test loss into an increasing-decreasing-increasing shape; the bias keeps falling, so the risk, the sum of the two, finds its minimum at an intermediate width when $\kappa$ is large (Theorem 3.1 of the source). The source states the shape of the curve only for $\kappa$ large enough: its Table 1 shows that when both the number of samples per dimension and the penalty are small the noise-dependent variance is unimodal and the final ascent never occurs.

Outside the setting of the theorem the source measures the same shape on networks that learn their features, and each experiment varies a different part of the model. The width is varied on two-layer ReLU networks on [[MNIST]] and on ResNet34 and ViT on [[CIFAR-10]] and [[CIFAR-100]], with cross-entropy or squared loss (Section 4.2). The density is varied for an InceptionResNet-v2 on Red Stanford Cars, which has real-world noisy labels and no straightforward way to vary its width (Section 4.3, Theorem 3.2 of Section 3.2). Stronger $\ell_2$ regularization and robust training methods against label noise exacerbate the final ascent (Sections 4.2 and 4.5), and more samples alleviate it (Section 4.2). None of these is the setting of Theorem 3.1.

```quote
In this work, we uncover an intriguing phenomenon where label noise leads to a final ascent in the originally observed double descent curve. Specifically, under a sufficiently large noise-to-sample-size ratio, optimal generalization is achieved at intermediate widths. Through theoretical analysis, we attribute this phenomenon to the shape transition of test loss variance induced by label noise.
```

> [!notation]
> - $\kappa$ — the noise-to-sample-size ratio $\sigma^2/(n/d)$, the noise variance over the number of samples per input dimension.
> - $\psi$ — the sample-to-input-dimension ratio $n/d$, which the source sets to infinity in its limit.

## Proof

The source computes the asymptotic expression of the noise-dependent variance of the test loss in Theorem 3.1 of Section 3.1, in the limit where the sample size, the input dimension and the width all tend to infinity with the sample size growing without bound relative to the input dimension ($n/d = \infty$, $\psi = n/d$ set to infinity) and the width-to-input-dimension ratio $p/d$ and the noise-to-sample-size ratio $\kappa$ fixed, and shows that it grows with the width; the derivation is in Appendix A.3. The empirical shapes are in Section 4.

## Remarks

- The paper is about the model-wise curve as the width grows; it does not speak to the epoch-wise curve or to the [[effective model complexity]].
- The first layer of the network is drawn from a stated law, $\mathcal{N}(0, 1/d)$, and the second is fitted exactly by ridge regression rather than trained, so the settings of the width and of the algorithm are part of the model and not free; the source states no condition that they could vary within.
- The theoretical setting is the random features model with ridge regression, not a network that learns its features; the experiments on ResNets and ViTs are empirical.
- The statement says that under a large enough noise-to-sample-size ratio the last descent of the [[double descent]] curve is replaced by an ascent, so that the minimum of the test loss sits at an intermediate width. Neither paper compares this statement with the conjecture [[Generalized double descent hypothesis]], which speaks of what raises or lowers the test error when the effective complexity is perturbed; the two statements do not overlap, so this result neither supports nor contradicts the conjecture. The comparison is the writer's, not the source's: the source's one mention of that line of work is that "[Nakkiran et al., 2020] considered regularization, but explored a different phenomenon than us" (Section 2), and it never names the effective model complexity.

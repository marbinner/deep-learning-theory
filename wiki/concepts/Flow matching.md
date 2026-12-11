---
type: concept
summary: "Generative models trained to regress a velocity field that carries noise to data."
home: "[[Architectures]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: established
review: draft
---

> [!claim]
> A flow is trained by regressing, over a family of conditional paths that each carry a single data sample, a velocity field onto the conditional velocity; the marginal velocity that this regression targets is the one whose flow carries a simple distribution to the data distribution, and the tractable conditional objective has the same gradients as the intractable marginal one.

**Flow matching** is a way to train a continuous normalizing flow as a generative model: instead of simulating the flow during training, the model is fitted by regression to a vector field that is known in closed form on each conditional path, and the flow that the regression produces carries a simple starting distribution to the data distribution. Flow Matching was developed by Lipman, Chen, Ben-Hamu, Nickel and Le ([[lipman2022flow]]), in co-incident work with the stochastic interpolant of Albergo and Vanden-Eijnden ([[albergo2022building]], which says "Co-incident works by Liu et al. (2022); Lipman et al. (2022) derive an analogous optimization to us"); both sit among the generative models that learn a time-indexed field that transports a noise distribution to a data distribution, alongside [[Diffusion models]] and [[Score matching]]. Flow Matching with diffusion paths coincides with the vector field of the deterministic probability flow of Song and others restricted to the conditional diffusion processes, and the source finds it a more stable and robust training alternative to score matching ([[lipman2022flow]], Section 4.1). The same construction appears as *interpolant-based conditional flow matching* of Tong, Fatras, Malkin, Huguet, Zhang, Rector-Brooks, Wolf and Bengio ([[tong2023improving]]), who pair the conditional paths with an optimal-transport coupling of the endpoints. The survey of Lipman, Havasi and others gathers the theory and the code of the family ([[lipman2024flow]]). The three theorems below are the backbone of the method: that the aggregated conditional velocity generates the marginal path, that the conditional objective has the same gradients as the marginal one, and — on the two extensions — that the optimal-transport coupling makes the marginal path an optimal transport path in the small-noise limit, and that the stochastic-interpolant velocity is the unique minimizer of a quadratic objective.

## Intuition

A continuous normalizing flow is a time-dependent velocity field $u_t(x)$ whose flow carries a distribution at time $0$ to a distribution at time $1$. The flow matching idea is to choose, for each data sample $x_1$, a *conditional* probability path $p_t(x \mid x_1)$ that starts at a simple distribution at $t = 0$ and concentrates on $x_1$ at $t = 1$, together with a *conditional* vector field $u_t(x \mid x_1)$ that generates it. The conditional path and field are simple by design — for a Gaussian conditional path the field is affine in $x$ and known in closed form — and the only unknown is how to mix them. The answer is the marginalization rule: the marginal vector field is the conditional one averaged over the conditional path, weighted by how likely each sample is to be at the point $x$ ([[lipman2022flow]], Eq. (8)). The first theorem below says that this aggregated field is exactly the field that generates the marginal path, the mixture of the conditional paths over the data distribution. The second theorem says that the natural tractable objective — regressing the model onto the *conditional* velocity — has the same gradients as the marginal one, so the modeller never needs to compute the marginal field. The whole method is then: design conditional paths and their closed-form velocities, and regress.

What the method buys over a score-based model is that the regression target is a velocity that is known exactly on each conditional path, so the training loss is an ordinary regression with no simulation of the flow. The two are related: a forward process with affine drift gives Gaussian probability paths, and the training algorithm for diffusion models is the same as training a flow matching model with the $x_0$-prediction parameterization, whose loss is denoising score matching ([[lipman2024flow]], Section 10).

## The smallest model that shows it

> [!notation]
> - $\mu$ — the mean of a conditional probability path, a function of time and of the data sample.

The smallest case that shows the mechanism is a single data sample and a Gaussian conditional path. Take the data distribution to be concentrated at $x_1$, the starting distribution to be a standard Gaussian, and the conditional path to be the Gaussian with mean $\mu_t(x_1) = t\, x_1$ and standard deviation $\sigma_t = 1 - (1-\sigma_{\min})t$ for a small $\sigma_{\min} > 0$, so that the path runs from the standard Gaussian at $t = 0$ to a Gaussian concentrated at $x_1$ at $t = 1$ ([[lipman2022flow]], Section 4). Its conditional velocity is the affine field

$$u_t(x \mid x_1) = \frac{\sigma'_t}{\sigma_t}\,(x - \mu_t) + \mu'_t,$$

which is the closed form of Theorem 3 of the source ([[lipman2022flow]], Section 4.1). With one sample the marginal path is the conditional path itself, the aggregated velocity is the conditional velocity, and the two theorems hold with no averaging at all. The interesting case is many samples: the marginal velocity is then the average of the affine conditional fields weighted by the marginal density, and it is this average — not any single conditional field — that generates the marginal path. The linear conditional path of the source, whose mean and standard deviation change linearly in time, is the optimal-transport displacement interpolant between the two Gaussians, and its conditional velocity is defined at every time in $[0,1]$ ([[lipman2022flow]], Section 4.1, Example II); it is the path the experiments of the source use.

## Formal statement

The three results below are the statements that the method rests on. Each is a note of its own, quoted from the paper that states it, and each names the condition it holds under.

The first is the marginalization property: the vector field obtained by aggregating conditional vector fields that generate conditional probability paths generates, through the continuity equation, the marginal probability path obtained by mixing those paths over the data sample.

![[The marginal vector field generates the marginal probability path]]

The second is the gradient equivalence that makes the method trainable: under positivity of the marginal density, the conditional and the marginal objectives differ by a constant that does not depend on the parameters, so their gradients are equal.

![[The conditional flow matching loss has the same gradients as the flow matching loss]]

The first extension pairs the conditional paths with an optimal-transport coupling of the endpoints: with the coupling given by an optimal transport plan and the conditional noise vanishing, the marginal path solves the dynamic optimal transport problem between the two distributions.

![[OT coupling makes the flow matching path optimal transport in the small-noise limit]]

The second extension is the variational view of Albergo and Vanden-Eijnden: under the standing assumption of their source, the velocity of the stochastic interpolant is the unique minimizer of a quadratic objective that needs only samples of the endpoints and of the time.

![[The stochastic interpolant velocity minimizes a quadratic objective]]

## Evidence and limits

The backbone results are proved where their sources put the proof: the marginalization property by substitution into the continuity equation and the gradient equivalence by comparing the two expectations term by term, both in Appendix A of [[lipman2022flow]], and the variational characterization by the first-order condition of a convex quadratic in Appendix B of [[albergo2022building]]. The optimal-transport limit of [[tong2023improving]] is stated as Proposition 3.4 under regularity assumptions, but the published paper's Appendix A is an empty heading and every proof reference reads "See proof on page .", so its derivation is not in the text. What the results do not say:

- **They are about the target field, not about a trained model.** The theorems identify the velocity the flow matching loss regresses onto and say that the conditional loss optimizes it in expectation; they say nothing about the optimization error of a network fitted to the loss. The paper's abstract claims the optimal-transport paths "result in better generalization" and its experiments report negative log-likelihood and FID, but no theorem is about generalization or memorization. The image experiments of the source (Section 6.1) are unconditional generation with the U-Net architecture of Dhariwal and Nichol: on CIFAR-10 and ImageNet 32 and 64 they report negative log-likelihood and FID against DDPM, score matching and score flow baselines, and on ImageNet 128 FID only, against a different comparison set; Section 6.3 is conditional sampling from low-resolution images.
- **The gradient equivalence is about expectations, not finite batches.** The source says the conditional objective allows unbiased estimates of the gradient of the marginal one; Tong et al. show that averaging the regression target over a batch of pairs drives its variance to zero, which the optimal-transport coupling already reduces ([[The conditional flow matching loss has the same gradients as the flow matching loss]], Remarks).
- **The positivity condition is assumed, not proved.** The theorems assume the marginal density is positive at every point and time; the sources do not prove that a given family of conditional paths keeps it positive ([[Positive marginal density along the probability path]]).
- **The optimal-transport statement is a limit.** For a fixed positive noise level the marginal path is the one of the smoothed endpoints, not the dynamic optimal transport path; the minimization holds only as the noise vanishes, and the regularity of the endpoints and of the plan is assumed ([[OT coupling makes the flow matching path optimal transport in the small-noise limit]], Remarks).
- **The variational statement is about the interpolant, not a network.** The quadratic objective is minimized by the velocity of the interpolant itself, uniquely where the density is positive; the source trains a network by stochastic gradient descent on an empirical version of it, and its Wasserstein bound grows with the exponential of the Lipschitz constant of the estimated velocity ([[albergo2022building]], Proposition 3).
- **The marginal velocity of the optimal-transport conditional paths is not itself an optimal-transport path** between the noise and the data; it is the conditional displacement map that is the optimal-transport interpolant ([[lipman2022flow]], Section 4.1, Example II; [[tong2023improving]], Proposition 3.3).

## Relation to other ideas

- [[Normalizing flows]] is the family flow matching belongs to: an invertible map whose likelihood is computed by the change-of-variables formula. Flow matching trains such a map by regressing its velocity field rather than by maximum likelihood on a fixed invertible architecture.
- [[Score matching]] and [[Diffusion models]] are the score-based counterparts: they learn the gradient of the log-density of a noising process, while flow matching regresses a velocity field on a chosen family of conditional paths. The two meet where a forward process with affine drift gives a Gaussian probability path and the training algorithm for diffusion models is that of a flow matching model with the $x_0$-prediction parameterization, whose loss is denoising score matching ([[lipman2024flow]], Section 10).
- The stochastic interpolant of [[albergo2022building]] is the same construction read variationally: its velocity is the unique minimizer of a quadratic objective, and the source connects that objective to the score of diffusion models in its Proposition 4 and to optimal transport in its Appendix D.
- The optimal-transport coupling of [[tong2023improving]] is the choice of endpoints that makes the marginal path an optimal transport path in the small-noise limit; the basic form of conditional flow matching with an independent coupling approaches the convolved endpoints instead ([[tong2023improving]], Proposition 3.3).
- The continuity equation that every statement above uses is the mass-conservation law of a flow: for a locally Lipschitz integrable vector field, the pair satisfies the continuity equation exactly when the field generates the path, for $t \in [0,1)$ ([[lipman2024flow]], Theorem 2); a flow is also equivalent to its velocity field, which defines it through an ODE ([[lipman2024flow]], Section 3.4.1).
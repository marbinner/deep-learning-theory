---
type: concept
summary: "How long stochastic gradient descent stays in a basin, by the basin's width, the noise and the learning rate."
home: "[[Training dynamics]]"
prerequisites: ["[[Stochastic gradient descent (definition)]]", "[[Basin of attraction]]", "[[Sharpness (definition)]]"]
frameworks: ["[[Stochastic differential equation approximations of SGD]]"]
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> How long stochastic gradient descent stays in a basin before its noise carries it out depends on the curvature of the minimum, the barrier around it, the shape of the noise and the ratio of learning rate to batch size: Gaussian diffusion gives an escape time exponential in the barrier and sharpness, while heavy-tailed stable noise gives a time in valleys that scales as a power of the inverse noise level, set by valley widths rather than depth.

**Escape from minima under SGD** is the study of how long a noisy training run remains near a local minimum of the training objective before the stochasticity of the gradient carries it over a saddle into another basin. The question is different from whether a minimum is linearly stable: [[Linear stability of minima under SGD]] asks whether small deviations are amplified at a fixed learning rate, while escape asks how often the noise accumulates enough to leave the basin even when the linear dynamics would hold the run near the minimum. It is also the mechanism behind the claim that SGD tends to find flatter minima: if sharp minima are left faster than flat ones, the time a run spends in a basin weights the minima it visits.

Three lines of theory answer the question under different assumptions about the noise. The diffusion theory of [[xie2021diffusion]] takes the gradient noise to be Gaussian and anisotropic, aligned with the Hessian near minima, and uses a Kramers calculation to obtain an escape time exponential in the barrier and in the batch size over the learning rate. [[zhu2019anisotropic]] instead derives a local short-time escaping efficiency for Gaussian noise with an arbitrary covariance and compares it for noise aligned with an ill-conditioned Hessian and for isotropic noise of the same trace. [[mori2022power]] derives a different, power-law escape rate for the mean-square loss by noticing that its gradient noise strength is proportional to the loss, so a random time change turns the dynamics into an additive-noise diffusion on the logarithm of the loss. [[simsekli2019tail]] instead assumes that the gradient noise is a symmetric stable law with a tail index below two and recalls a metastability theorem for Lévy-driven diffusions in one dimension, where a jump can leave a valley without climbing its wall and the time to move scales as a power of the inverse noise level rather than exponentially with the depth of the valley. The page records these theories separately because they rest on assumptions that do not all hold at once.

## Intuition

Near a minimum, the objective is approximately quadratic and the noise pushes the parameters along directions of curvature. The first question is therefore local: if the run starts exactly at a minimum, how fast does the expected loss rise? [[Escaping efficiency of a minimum under SGD]] measures that expected rise at a short time. For a quadratic basin with Hessian $H$ and constant diffusion covariance $C$, it is $\frac{1}{4}\operatorname{tr}((I-\exp(-2Ht))C)$ and, at short times, $\frac{t}{2}\operatorname{tr}(HC)$. The trace weights every noise direction by its curvature, so noise that points along a stiff direction raises the loss faster than noise of the same total strength that points along a flat one. If the Hessian has a few very large eigenvalues and the noise covariance is concentrated on their eigenvectors, the short-time escape tendency is much larger than for isotropic noise of the same trace, which is the content of the anisotropic comparison of [[zhu2019anisotropic]].

The local quantity does not yet tell how long the run stays in the basin. To leave, the trajectory must reach the boundary of the basin, which passes through a saddle point of the loss. For a diffusion with continuous paths, Kramers theory balances the probability mass sitting in the valley with the small probability current that crosses the saddle. In the low-noise limit the mass concentrates near the minimum and the current concentrates near the saddle, so the mean exit time is the exponential of the barrier height divided by an effective temperature. When the noise covariance is proportional to the Hessian, the temperature is not uniform: it is proportional to the curvature along the escape direction, and to $\eta/B$. The result is that the exponent is the barrier multiplied by $B/\eta$ and by a combination of the inverse curvatures at the minimum and at the saddle. Increasing the batch size or decreasing the learning rate therefore makes escape exponentially slower, and a sharper minimum along the escape path has a smaller exponent and is left sooner.

Mori's route shows how the form of the noise changes the law of escape. For the mean-square loss, the noise covariance is approximately proportional to the current loss value and to the Hessian at the minimum. The noise therefore vanishes at a global minimum where the loss is zero and is multiplicative in the loss elsewhere. Changing time by integrating the loss along the trajectory turns this multiplicative-noise diffusion into an additive-noise diffusion for the logarithm of the loss. The barrier is then a difference of logarithms, and the stationary probability and probability current give an escape rate that is a power of the ratio of the loss at the saddle to the loss at the minimum, with an exponent set by the batch size, learning rate, path curvature and effective dimension, rather than an exponential of the linear loss difference.

If the noise is heavy-tailed, a trajectory can leave a valley by a jump over its wall, so the height of the wall is no longer the controlling quantity. For a symmetric stable noise of tail index $\alpha<2$, the continuous-time limit is a jump process. In one dimension the limiting description at long times is a continuous-time Markov chain on the local minima, whose transition rate between valleys is set by the distances from the minimum to the maxima on either side raised to the power $-\alpha$. Rescaling time by $\varepsilon^{-\alpha}$ removes the noise scale $\varepsilon$, so the time between valleys scales as $\varepsilon^{-\alpha}$, a power of the inverse noise level; the depth of the valley does not appear in the transition rates, and the invariant distribution spends more time in wider valleys.

## The smallest model that shows it

The smallest model with a minimum has one parameter and a quadratic objective $\mathcal{L}(\theta)=\frac{1}{2}H\theta^2$ with curvature $H>0$. With constant Gaussian noise of variance $C$, the short-time escaping efficiency of [[The escaping efficiency of a quadratic minimum is set by the trace of the Hessian times the noise covariance]] is $\frac{C}{4}(1-\exp(-2Ht))$: at short times it is $\frac{1}{2}HCt$, so a sharper minimum or larger noise raises the expected loss faster. If the noise covariance is proportional to $H$ with a factor set by the learning rate over the batch size, the rise is faster still in the sharp direction. This one-dimensional quadratic has no saddle and no other basin, so it shows the local mechanism only.

To show a global escape, take one parameter with two minima separated by a local maximum, with quadratic approximations around the minimum and the maximum. This is the setting of [[The mean time to escape a valley under SGD grows exponentially with the barrier and the batch-size-to-learning-rate ratio]] with one escape direction: all curvature along the escape path is scalar. Let the barrier be $\Delta\mathcal{L}$ and let the curvatures at the minimum and at the saddle be $h^\star$ and $|h^{\mathrm{s}}|$. The mean time to cross the barrier is $2\pi\exp(2B\Delta\mathcal{L}(s/h^\star+(1-s)/|h^{\mathrm{s}}|)/\eta)/|h^{\mathrm{s}}|$ from that result. For example, when both curvatures equal one and the barrier is one, the exponent is $2B/\eta$, so changing $B/\eta$ from $10$ to $20$ changes the mean time from $2\pi\mathrm{e}^{20}\approx 3.0\times10^9$ to $2\pi\mathrm{e}^{40}\approx1.5\times10^{18}$: an exponential dependence on the learning-rate ratio rather than a power. The same one-dimensional double well is the setting of [[Under heavy-tailed gradient noise the time to move between valleys scales as a power of the inverse noise level]], where the transition rate between the two minima is set by the inverse power of the distance from one minimum to the maximum; its time scale grows only as a power of the inverse noise level, and the depth of the wells drops out of the rate.

## Formal statement

The local quantity is the expected loss increase produced by the noise before the trajectory has left the quadratic neighborhood of a minimum.

![[Escaping efficiency of a minimum under SGD]]

The global quantity is the probability current that leaves the basin divided by the probability still inside it.

![[Escape rate from a basin]]

The local Gaussian theory uses a quadratic minimum and a constant Gaussian diffusion covariance.

![[Quadratic loss near a minimum]]

![[Gaussian gradient noise with a constant covariance]]

Under those conditions the escaping efficiency is determined by the trace of the Hessian times the noise covariance.

![[The escaping efficiency of a quadratic minimum is set by the trace of the Hessian times the noise covariance]]

If the Hessian is ill-conditioned and the noise covariance is aligned with its largest eigenvector, the short-time indicator is much larger than for isotropic noise of the same trace.

![[Anisotropic noise aligned with an ill-conditioned Hessian escapes faster than isotropic noise]]

For escape from the whole basin, the Gaussian diffusion theory adds a second-order approximation near critical points, quasi-equilibrium near minima, and a small-noise (low-temperature) limit, with the noise covariance proportional to the Hessian divided by the batch size.

![[Quadratic loss near critical points]]

![[Quasi-equilibrium near minima]]

![[Small noise scale]]

![[The mean time to escape a valley under SGD grows exponentially with the barrier and the batch-size-to-learning-rate ratio]]

For the mean-square loss, the multiplicative-noise change of time gives a power-law escape rate under the quasi-stationary, single-path and low-dimensional-subspace assumptions of its note.

![[The escape rate from a local minimum under SGD is a power law in the loss ratio between the minimum and the saddle]]

For the heavy-tailed alternative, the gradient noise is a symmetric stable vector and the objective is one-dimensional with non-degenerate extrema and a growing gradient.

![[Gradient noise is a symmetric stable vector]]

![[The objective is one-dimensional with non-degenerate extrema and growing gradient]]

In that setting the rescaled process converges to a Markov chain on the minima whose rates are set by valley widths.

![[Under heavy-tailed gradient noise the time to move between valleys scales as a power of the inverse noise level]]

## Evidence and limits

The short-time escaping efficiency is a local quadratic calculation: it is exact for the Ornstein–Uhlenbeck approximation of a quadratic minimum with constant noise covariance, and it says nothing by itself about crossing a barrier. The anisotropic comparison is a matrix inequality for the short-time indicator; its source derives it as a chain of lower bounds and writes the conclusion in order notation, and it assumes a noise covariance aligned with the top Hessian eigenvector, which the paper motivates rather than proves for a general network.

The exponential escape-time formula of [[xie2021diffusion]] is derived under Assumptions 1, 2 and 3 for its continuous-time diffusion approximation. The derivation assumes that the density is close to equilibrium in the valley, that a single most probable path dominates the escape, that the loss is quadratic near the critical points and that the noise is small (more precisely, that $\eta/B$ is small). The paper reports SGD experiments for the Styblinski–Tang function and for fully connected networks of depth $2$ and width $10$ on four datasets, where minus the logarithm of the measured escape rate varies approximately linearly with the reciprocal of the source's sharpness scaling (the factor by which rescaling multiplies the Hessian), with batch size and with inverse learning rate (Section 4, Figures 4 and 5, and Appendix D, Figures 10–12; Figure 6 is for SGLD).

The power-law rate of [[mori2022power]] rests on additional approximations: a decoupling approximation for the mean-square loss, the neglect of some terms in the covariance, a continuous-time SDE limit, quasi-stationarity, a single escape path, Hessian outliers and a low-dimensional dynamics. Its source tests the formula on linear regression and on a small network trained on MNIST using a mean first-passage time as a proxy (Section 5.3). [[mori2022power]] notes that its escape rate is a power law in the ratio $\mathcal{L}(\theta^{\mathrm{s}})/\mathcal{L}(\theta^\star)$ rather than an exponential of the difference $\Delta\mathcal{L}$, and that in its calculation the noise strength is proportional to the loss and vanishes at a zero-loss global minimum, whereas the standard exponential escape-rate formula predicts a non-zero rate even there (Section 4). The exponential escape-time theory of [[xie2021diffusion]] uses the Hessian-proportional covariance $H/B$, not a constant covariance (Section 2, Eq. (6)).

The Lévy metastability result of [[simsekli2019tail]] is a rigorous theorem for a one-dimensional continuous-time SDE driven by an $\alpha$-stable Lévy process, recalled from Pavlyukevich [42]; it is not a theorem about the discrete SGD recursion, which the source names as an open problem. It assumes a one-dimensional objective with non-degenerate minima and maxima and a growing derivative, and it takes the noise to be symmetric stable with tail index $\alpha<2$. The source argues from its tail-index measurements that the gradient noise in deep networks is heavy-tailed, while [[Heavy-tailed gradient noise]] records that other measurements find Gaussian noise at large batch sizes; the two lines of evidence are contested. The wiki also has no proof that the continuous-time diffusion approximation predicts the discrete escape-time distribution with anisotropic noise; that question is planned as [[Lifetime of a diffusion approximation to SGD]].

At fixed noise covariance, sharper directions produce larger local escaping efficiency; in the Gaussian barrier theory, a sharper minimum along the escape path lowers the exponent; and in the Lévy theory, it is the width of the valley in parameter space, not the curvature at its bottom, that appears in the rates. On generalization, [[zhu2019anisotropic]] writes that anisotropic noise helps escape sharp minima towards flatter minima that typically generalize well (Abstract); [[xie2021diffusion]] presents its theory as explaining how minima selection depends on sharpness and hyperparameters (Abstract); [[mori2022power]] notes that flatness alone does not ensure good generalization (Section 1).

No figure of this wiki plots escape from a basin of stochastic gradient descent: the figures on linear stability and on the edge of stability describe different objects. The page therefore shows no figure.

## Relation to other ideas

[[Linear stability of minima under SGD]] is the neighboring local question. Stability asks whether the linearized dynamics at a fixed learning rate keeps deviations near a minimum, and its threshold is set by sharpness and batch size; escape asks how long it takes for the noise to leave a basin that may be linearly stable.

The structure of the noise is the subject of [[SGD noise]]. The Gaussian diffusion theories of this page use the two properties surveyed there—covariance and scale—with the covariance either constant or aligned with the Hessian, while the heavy-tailed theory uses the shape of the noise and its [[Tail index]].

[[Implicit regularization of SGD]] and [[Flat minima]] give the motivation for asking how escape time depends on sharpness: if sharp minima are left sooner, a long run spends more of its time in flat basins. The escape-time theorem of [[mori2022power]] concerns escape from a basin, and that paper notes that flatness alone does not ensure good generalization (Section 1). [[Edge of stability]] is different again: it concerns the rise of sharpness along a full-batch trajectory, whereas the escape rates here are evaluated at minima of a fixed objective.

The continuous-time framework behind every result on this page is [[Stochastic differential equation approximations of SGD]]; the lifetime question for those approximations is the planned open problem [[Lifetime of a diffusion approximation to SGD]]. The stationary distribution of the diffusion, the subject of [[SGD as a Bayesian sampler]] and of [[Constant-step-size SGD has a Gaussian stationary distribution]], is a different long-time limit: the escape rate describes the flux between basins rather than only the shape of the distribution within one.

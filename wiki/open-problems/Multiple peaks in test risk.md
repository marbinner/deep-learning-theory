---
type: open-problem
summary: "When do groups of features learned at different times produce distinct peaks in population risk as sample size grows?"
home: "[[Open problems]]"
prerequisites: ["[[Double descent]]", "[[Multiple descent]]", "[[Kernel ridge regression]]"]
status: open
review: draft
---

> [!open]
> Fix a data distribution, target, model or kernel, estimator and loss; when do groups of features that are learned at different sample scales produce distinct local maxima in population risk as the sample size grows?

> [!notation]
> - $N_k$ — the number of spherical harmonics of degree $k$ in dimension $d$, in the spherical-harmonic results of this page; the source writes it `N(d,k)`.

## The question

A risk curve can turn more than once as the size that controls a model's capacity grows.

![[Multiple descent of a risk curve]]

The axis of capacity can be the number of features, the width, the dimension, or the number of training examples, which acts in the opposite direction: adding examples lowers a fixed model's capacity. This page asks about the sample-size axis. Fix the data distribution, the target, the kernel or model family, the estimator and the loss, and vary only the sample size $n$. A *sample-wise peak* is a local maximum of the population risk as a function of $n$. Two peaks are the [[Double descent|double-descent]] case; three or more are multiple sample-wise descent.

The proposed mechanism is that features are not all learned at the same sample size. In a rotationally invariant kernel the eigenfunctions split into spherical-harmonic degrees, and the degree-$k$ space is learned when the sample size reaches the number of harmonics of that degree. If several degrees have enough kernel weight and target power, each could produce its own peak as its modes pass through their critical sample size, giving a sequence of peaks rather than one. The question is when this happens in general, and in particular when it happens for features that a network learns rather than for a fixed kernel.

No paper the page cites states the general question as a precise conjecture, and this page states no conjecture of its own. What is missing for a precise general statement is a definition of a group of features and of the sample size at which the group is learned which applies beyond eigenfunctions of a fixed kernel, conditions on the gap between groups and on their target power which guarantee that each produces a separate local maximum rather than a shoulder of its neighbour, and a statement of whether the curve is the population risk at fixed input dimension or an asymptotic limit in dimension and sample size together. For fixed dot-product kernels on the uniform sphere some of these choices are made precisely in the results of [[xiao2022precise]] below, and the limits of what is proved there are part of what remains open.

## What is known

**The degrees of a dot-product kernel are learned one after another.** Spectral analysis of kernel regression on the sphere predicts that at a sample size that is a fixed power of the input dimension, the modes below that power are already learned, the modes at that power are being learned, and the modes above it are not. This is the heuristic result of [[bordelon2020spectrum]]:

![[Kernel regression learns the modes of a dot-product kernel degree by degree]]

The modes in that result are spherical harmonics, and the result groups them by degree because the degree-$k$ harmonics share one eigenvalue. The source states three per-mode stages for a sample size proportional to a power of the dimension with a large proportionality constant: modes below that power are perfectly learned, modes at that power are learned at an inverse-square rate in that constant, and modes above it are not learned. It does not sum the modes to state that the total risk rises and falls at these scales.

**For dot-product kernel regression the learning curve is known at each polynomial scale and can have a peak near each one.** [[xiao2022precise]] turns the heuristic stages into proved asymptotic formulas for inputs uniform on the unit sphere, a dot-product kernel with nonvanishing low-degree Legendre coefficients, and a target whose spherical-harmonic coefficients are random and isotropic from some degree up. Under these conditions the empirical spectrum of the degree-$r$ spherical harmonics is Marchenko–Pastur at the critical scale:

![[Degree-r spherical harmonics have a Marchenko-Pastur empirical spectrum]]

The test error at that scale is an explicit bias plus variance:

![[The asymptotic test error of dot-product kernel regression at a polynomial scale has a bias-variance form]]

Gluing the formulas over all degrees gives a closed-form sample-wise learning curve:

![[The learning curve of dot-product kernel regression is given by the sum over spherical-harmonic scales]]

The variance transform of each degree is peaked when the ratio of the number of harmonics of that degree to the sample size is one, and its height is governed by the effective regularization of that degree. In the glued curve the variance contribution of degree $r$ is peaked near $n \asymp N_{\le r} \sim d^r/r!$, so the curve can have a local maximum near that sample size for each degree with a nonzero kernel coefficient:

![[Dot-product kernel regression can have a sample-wise peak near each polynomial scale]]

The peak is not unconditional. Among the assumptions are inputs on a uniform sphere, a fixed dot-product kernel, Gaussian label noise, a ridge penalty, and a target averaged over random isotropic high-degree coefficients. The height of the $r$-th peak scales with the square root of the effective regularization, which depends on the ratio of the degree-$r$ kernel coefficient to the coefficients above it and on the ridge penalty; taking a small spectral gap or a large enough ridge penalty makes the peaks small.

The experiments of the same source illustrate both sides. For a polynomial kernel on spherical data, the ridgeless curve has four peaks, and increasing the ridge penalty reduces the number to three, two, one and zero ([[xiao2022precise]], Appendix E.2). For one-hidden-layer convolutional kernels on spherical data, a large spectral gap between successive eigenspaces produces clear multiple peaks, while a small gap makes the curve monotone (Section 6 and Figure 1). On CIFAR-10, the authors report that the neural tangent kernel spectra of the three architectures they test are continuous and have no sizeable spectral gap, and their test curves decay monotonically as power laws (Appendix E.3). The same paper extends the asymptotic analysis to one-hidden-layer convolutional kernels and checks the formulas against simulations down to small input dimensions (Sections 5 and 6).

**With one group of modes there is only one scale and at most one peak.** For a white band-limited spectrum, all nonzero eigenvalues are equal and the sample size counts against one number of modes. The heuristic computation of [[canatar2021spectral]] gives an explicit risk as a function of the ratio of samples to modes; in the interpolation limit with zero ridge penalty and label noise that curve is non-monotonic and has a single peak at the interpolation point, and with positive ridge penalty it is non-monotonic under the noise condition of Eq. (8), with a peak near one plus the ridge penalty; the optimal ridge penalty can remove the peak:

![[Kernel regression with a white band-limited spectrum has a double descent peak with noise]]

[[canatar2021spectral]] states that the description of rotation-invariant kernels on isotropic distributions reduces to this white band-limited model in each learning stage, and [[xiao2022precise]] reports that larger gaps between successive eigenspaces trigger the multiple-descent phenomenon while small gaps make the learning curve monotonic (Appendix E.3). In deep networks, the empirical study of [[nakkiran2021deep]] reports sample-wise non-monotonicity near the threshold where the model first fits its training set, alongside the model-wise and epoch-wise versions:

![[Double descent in deep networks]]

That study focuses on a single critical regime near the interpolation threshold; it does not report several separated sample-wise peaks or identify them with distinct groups of features.

**Multiple descent has been established on other capacity axes.** In linear regression with a fixed sample size, once the number of features is above the interpolation threshold ($d \ge n+8$ in the source), the distribution of the features can be chosen so that adding features realizes any prescribed sequence of ascents and descents:

![[Linear regression can have any prescribed sequence of ascents and descents]]

For the minimum $\ell_1$-norm interpolator in sparse linear regression with Gaussian design and Gaussian noise, the asymptotic population risk has a triple descent as the number of features per sample grows, falling, rising and falling again when the sparsity ratio is small enough:

![[The minimum l1-norm interpolator has a triple descent]]

For minimum-norm kernel interpolants, varying the input dimension as a power of the sample size gives a risk upper bound of multiple-descent shape, with alternating valleys as the exponent changes; the source states that a matching lower bound is open:

![[Minimum-norm kernel interpolants have a multiple-descent risk bound]]

These results give multiple peaks or multiple-descent upper-bound shapes on other capacity axes, and identify designed feature distributions and signal sparsity as mechanisms. They vary the number of features or the dimension at a fixed sample size, or the scaling exponent between dimension and sample size.

## What a solution would have to show

A general answer would make the informal notion of groups of features precise and give conditions under which the groups produce distinct peaks. At least the following would need to be specified.

- **Groups and their sample thresholds.** For a fixed kernel the spherical-harmonic degrees are a canonical grouping, with a degeneracy of order $d^k/k!$ and a threshold sample size equal to that degeneracy. A general result would have to define the analogous groups for a kernel with a general spectrum, for random features, and for learned features: eigenvalues or spectral bands for fixed features, or directions and timescales for feature learning. It would also have to say how to measure whether two groups are learned at separated sample sizes rather than overlapping.
- **Conditions for a peak to survive the sum.** The peak of a group's variance term is not enough: the total risk adds the biases and variances of all groups. The proved spherical-harmonic result uses a spectral gap between degrees and an effective regularization that makes the peak height large; a solution would state inequalities on the gaps, target powers, label noise and ridge penalty that guarantee a local maximum in the total risk, and would predict how many peaks there are rather than only that the curve can be non-monotone. It should also explain when peaks disappear, as the ridge and spectral-gap experiments of [[xiao2022precise]] show they can.
- **Deterministic targets and pointwise statements.** The theorems of [[xiao2022precise]] average the test error over random isotropic target coefficients above the critical degree. The source states that proving the same learning curves for a deterministic label function remains open, although its simulations for fixed draws of the label function look like the averaged curves. A solution would need a pointwise statement for each target, with conditions on its harmonic coefficients, or a counterexample showing that averaging is essential.
- **Beyond fixed kernels on the uniform sphere.** The input distribution in the proved results is the uniform measure on a sphere, and the estimator is kernel ridge regression with a fixed kernel. The source names extension to the random-feature setting and to feature learning as future work (Section 7). Its CIFAR-10 check reports that the neural tangent kernel spectra of the three architectures tested are continuous and that the learning curves are monotonic power laws; it says that the absence of a sizable spectral gap is the main cause of the multiple-descent phenomenon in the spherical model, and that a gap remains between the results and natural data (Appendix E.3). Whether a natural-data example or a trained network can have several separated sample-wise peaks, and how feature groups would be defined in a continuous spectrum or in feature learning, is left open.
- **What the related multiple-descent results leave out.** The construction of [[chen2021multiple]] prescribes the distribution of each added feature and varies model size at fixed sample size; the exact asymptotics of [[li2021minimum]] vary the number of features per sample for an i.i.d. Gaussian design; the bound of [[liang2020multiple]] varies the power relating dimension and sample size and is only an upper bound. The bound of [[liang2020multiple]] can also be read as varying the sample size at fixed dimension, but only as an upper bound. The empirical sample-wise non-monotonicity of [[nakkiran2021deep]] is for trained networks but is not resolved into several peaks or attributed to feature groups; [[bordelon2020spectrum]] and [[canatar2021spectral]] give the spectral intuition but in heuristic form.

An ideal solution would therefore have two parts: a theorem or exact limit in a model with several distinguishable feature scales that gives the location, height and survival of a local maximum for each scale under explicit conditions, and a controlled experiment on a learned-feature model where the groups and their thresholds can be measured independently and the predicted number and order of sample-wise peaks can be tested.

## Approaches tried

- **Asymptotic spherical-harmonic analysis of fixed kernels** ([[xiao2022precise]]). Prove the Marchenko–Pastur law for each degree, derive a closed-form bias and variance at the polynomial sample scale $n \asymp d^r/r!$, glue the scales into one learning curve, and read off the variance peak of each degree; compare with simulations for dot-product and one-layer convolutional kernels and vary the spectral gap and ridge penalty. This is the approach on the page that proves non-monotonicity of the learning curve near each polynomial scale; the multiple-peak curves are shown in its figures. It stopped at a fixed kernel on the uniform sphere, averaged over random isotropic target coefficients, with peaks conditional on the effective regularization and with the natural-data and feature-learning cases left open.
- **Spectral learning stages and band-limited models** ([[bordelon2020spectrum]], [[canatar2021spectral]]). Approximate the per-mode error by a continuous sample-size argument or a replica calculation, identify the three learning stages of a dot-product kernel on the sphere, and solve the white band-limited spectrum exactly within the approximation to get a single noise-induced peak and the optimal penalty. The two papers give the degree-by-degree stage picture and an effective-noise, effective-ridge reduction for rotation-invariant kernels; [[xiao2022precise]] notes that their closed-form learning-curve predictions come from nonrigorous statistical-physics methods. These derivations are heuristic, and in the multiple-stage setting they do not prove that the summed risk has distinct local maxima or how they survive.
- **Multiple descent along other capacity axes** ([[chen2021multiple]], [[li2021minimum]], [[liang2020multiple]]). Construct feature distributions that prescribe ascents and descents as features are added, characterize the exact asymptotic risk of the minimum $\ell_1$-norm interpolator as the feature-to-sample ratio varies, and bound the risk of minimum-norm kernel interpolants when the dimension is a power of the sample size. These give several peaks in linear models, a triple descent in sparse linear regression, and an upper bound of multiple-descent shape for minimum-norm kernel interpolants. Their results are stated for capacity or scaling-exponent axes, and the kernel risk result is an upper bound without a matching lower bound.
- **Empirical sample-wise curves of deep networks** ([[nakkiran2021deep]]). Train convolutional networks, residual networks and transformers while varying the number of training examples, and locate the regime where additional examples hurt near the interpolation threshold; connect the sample-wise curve to the model-wise and epoch-wise curves through effective model complexity. This shows that sample-wise non-monotonicity occurs in learned-feature models. It stopped at a single critical regime and did not isolate several separated peaks, vary a controlled spectral gap, or connect the peaks to groups of features learned at different sample sizes.

---
type: open-problem
summary: "How many fresh examples are needed to detect a gap between generators that a discriminator trained alongside them cannot distinguish?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> How many fresh examples from each distribution are needed before an empirical neural net distance of a given discriminator class detects a gap between two distributions that a discriminator trained alongside a generator cannot distinguish, as a function of the discriminator's parameter count, architecture and the gap size? (No source states this as a conjecture; the question is the writer's framing of what the results below leave out, and the one-sentence summary is the planned description of the page.)

> [!notation]
> - $N$ — the number of fresh examples from each distribution in a sample complexity $N(p,\delta,\varepsilon)$.
> - $\mu$, $\nu$ — the data distribution and the second distribution, either a generator distribution or an empirical distribution as the context states.
> - $\hat\mu_n$ — the empirical distribution of $n$ independent samples from the data distribution.
> - $\delta$ — the failure probability of a high-probability statement.
> - $\varepsilon$ — the error tolerance of a statement, either a divergence error or an empirical optimization error as the embedded statement specifies.
> - $\psi$ — the concave measuring function on $[0,1]$ of an F-divergence.
> - $\kappa_\psi$ — the Lipschitz constant of the measuring function $\psi$.
> - $J$ — the Lipschitz constant of the discriminator class in its parameters.
> - $\Delta$ — the uniform bound on the absolute value of a discriminator or measuring function.

## The question

A [[Generative adversarial networks|generative adversarial network]] trains a generator against a discriminator that is itself a finite-parameter network. The quantity that the trained discriminator defines is the [[Neural net distance|neural net distance]] of its class: the largest difference between the discriminator's expected outputs on the data distribution $\mu$ and on the generator distribution $\nu$. On a finite training sample one can only evaluate the empirical version of that distance, and the discriminator is fitted to the same empirical distributions. The question is how many fresh examples from $\mu$ and $\nu$ must be drawn before the empirical distance can reveal a distributional gap that the discriminator class, trained on the original finite sample, does not detect.

Stated with the objects of the wiki, let $\mathcal{F}$ be a class of $p$-parameter discriminators and let $d_{\mathcal{F}}$ be its neural net distance. What is sought is a sample complexity $N(p,\delta,\varepsilon)$ and a notion of detection with the following property: whenever two distributions $\mu$ and $\nu$ are separated in a stated sense by at least $\varepsilon$, an empirical estimate of $d_{\mathcal{F}}(\mu,\nu)$ computed from $N$ fresh examples from each detects the gap with probability at least $1-\delta$; and when fewer examples are used, a discriminator of the class cannot reliably separate them from the distributions it can match. None of the opened papers states this as a conjecture with such a notion of detection. What is missing for a precise statement is a definition of what counts as detecting a gap (whether the population neural net distance must exceed $\varepsilon$, or the discriminator must classify fresh samples better than chance), and whether the discriminator is fixed after training on the original sample or retrained on the fresh ones. The results below measure the population and empirical neural net distances and the sample size needed to estimate them; they do not specify the joint training dynamics of the two players.

## What is known

The central object is the [[F-divergence with a measuring function]] and its special case the [[Neural net distance]] of a class of discriminators. In a [[Generalization against a learned discriminator|GAN]] the evaluation metric is often such a distance, and a discriminator trained against the generator selects one function from the class. This page frames its question around how well the population value of that distance can be recovered from fresh samples: the results below give a fresh-sample upper bound, a matching lower bound for sub-Gaussian distributions and ReLU networks, and statements about generators chosen by empirical minimization. The behavior of a discriminator trained alongside a generator rather than estimated from fresh samples is the part of the question this page frames as open.

The first result is the uniform convergence bound of [[arora2017generalization]] for a parametric discriminator class.

![[F-divergence with a parametric discriminator class generalizes from fresh samples]]

The bound says that evaluating the divergence on fresh samples of both distributions gives, with probability at least $1-\exp(-p)$, an estimate within $\varepsilon$ of the population value uniformly over all $p$-parameter discriminators of the class. The sample size grows as $p\Delta^2\log(J\kappa_\psi p/\varepsilon)/\varepsilon^2$ for a universal constant $c$, so the cost of a fresh evaluation is polynomial in the discriminator's size. The source's proof covers the parameter space by a net and uses the parameter-Lipschitz property of the discriminator class. The theorem concerns fixed distributions $\mu$ and $\nu$ and their empirical versions.

The paper also shows that the same bound holds for all generators visited during a training run, without redrawing the real examples at each iteration.

![[The generalization bound for an F-divergence holds across training iterations]]

This extends the fresh-sample guarantee from one generator to the $K$ generators of a run with $\log K\le p$: the real-data empirical distribution $\hat\mu_n$ is drawn once, and fresh generated samples are drawn from each generator distribution after it is fixed. The corollary says that once a generator at an iteration is fixed, its divergence from the real distribution is close to the empirical divergence with the same sample size as before.

In the opposite direction, the same bound implies that a small discriminator class cannot notice that a generator has collapsed onto a finite sample.

![[A low-capacity discriminator cannot detect a lack of diversity]]

This is the precise form of the reservation behind the question: with $p$ parameters the empirical distribution of $n$ samples is at neural net distance at most $\varepsilon$ from the true distribution itself once $n$ is of order $p/\varepsilon^2$, and adding samples from the data does not help because the capacity of the discriminator is the bottleneck. A GAN whose generator reproduces the finite training set can therefore look close to the data in the neural net distance of a small discriminator class even when its support has only $\tilde O(p/\varepsilon^2)$ points and the population distribution has far more diversity. In the same paper, [[Jensen-Shannon divergence and Wasserstein distance do not generalize from empirical samples|Lemma 1]] shows that for Gaussian samples the Jensen-Shannon divergence and the Wasserstein distance do not generalize from empirical samples with any polynomial number of examples.

![[Jensen-Shannon divergence and Wasserstein distance do not generalize from empirical samples]]

The lemma isolates the failure of the stronger divergences: for an isotropic Gaussian in dimension $d$, the Jensen-Shannon divergence and the Wasserstein distance between the distribution and its empirical version remain bounded away from zero for every polynomial sample, while the empirical version of a memorizing generator can match the empirical distribution. [[arora2017generalization]] shows by Lemma 1 that the empirical Wasserstein distance is not tracked by its population value for Gaussian samples, and by Corollary 3.2 that a low-capacity neural discriminator class can fail to distinguish a distribution from its empirical version.

For the weaker distance the dependence on the discriminator class is completely explicit in the generalization bound of [[zhang2017discrimination]].

![[Neural distance generalization depends only on the discriminator class]]

The excess population neural distance of a generator returned by training is bounded by the Rademacher complexity of the discriminator class, a sampling term of order $\sqrt{\log(1/\delta)/n}$ times the uniform bound on the discriminators, and the optimization error $\varepsilon$. There is no term for the size or complexity of the generator family. The source notes that this is a balance: a discriminator class must be large enough to distinguish distributions and small enough to keep its Rademacher complexity small (Section 3.1 of [[zhang2017discrimination]]). In this bound the discriminator is the evaluation class, and the generator enters only through its empirical optimization error; the statement is therefore a statement about a generator chosen with the empirical objective, not a theorem about the joint trajectory of gradient updates.

How many fresh samples the neural net distance itself needs from two distributions was settled to leading order by [[ji2018minimax]], for sub-Gaussian distributions and feed-forward ReLU discriminators. The upper bound shows that the empirical distance converges at the inverse square root rate in each sample size.

![[The empirical neural net distance attains the minimax rate on sub-Gaussian distributions]]

The matching lower bound shows that no estimator of the neural net distance can do essentially better, even with an arbitrary estimator rather than the empirical one.

![[No estimator of the neural net distance beats the inverse square root sample rate]]

For the unbounded-support sub-Gaussian class and ReLU networks with bounded layer norms, the minimax error rate is $\max\{n_\mu^{-1/2},n_\nu^{-1/2}\}$, multiplied by a constant that involves the product of the Frobenius norm bounds of the layers and the mean bound. The source also proves the same rate for bounded-support sub-Gaussian distributions and for the `\|\cdot\|_{1,\infty}` parameter bounds, and leaves a $\sqrt{L}$ gap in the depth dependence open (Section 3.3 of [[ji2018minimax]]). These are fresh-sample statements about two fixed distributions; they assume independent samples from both distributions.

Finally, the evaluation literature of [[gulrajani2020towards]] states the obstruction that any sample-estimable divergence shares, in terms of the criterion that a useful evaluation metric should not be won by memorizing the training set.

![[A divergence estimable from few samples cannot distinguish a distribution from its squared-size empirical version]]

If a divergence can always be estimated within $\varepsilon$ from $n$ points of its second argument, then its values on a model distribution and on an empirical version of that distribution with $n^2$ points differ by less than $2\varepsilon$; the source calls such a divergence insensitive to diversity to some extent (Section 3.1 of [[gulrajani2020towards]]). The paper defines the baseline that a model should beat, [[Outperforming training set memorization]], and suggests that when a divergence can be estimated with a small sample, finding a model that beats it may be very difficult (Section 3.3 of [[gulrajani2020towards]]); the sample size required to estimate the divergence upper-bounds its sensitivity to diversity (Section 3.1 of [[gulrajani2020towards]]).

The fresh-sample bounds above give sample sizes for estimating the neural net distance of a fixed distribution pair, and Corollary 3.2 of [[arora2017generalization]] shows a low-capacity discriminator class that does not detect a lack of diversity; the minimax bounds of [[ji2018minimax]] give matching rates in terms of the sample sizes. None of these statements follows a discriminator trained jointly with a generator on the empirical data and asks how many fresh examples are required to expose a gap that the trained discriminator hides.

No interactive figure of this wiki plots the quantity that these results are about, so the page shows none.

## What a solution would have to show

A complete solution would either prove or refute a statement of the following shape: for a discriminator class $\mathcal{F}$ of $p$ parameters and a pair of distributions $(\mu,\nu)$ separated in a stated metric by at least $\varepsilon$, either the empirical neural net distance on $N(p,\delta,\varepsilon)$ fresh examples from each detects the gap with probability at least $1-\delta$, or there is a distributional gap that no discriminator trained jointly with a generator can detect with that budget. The fresh-sample bounds of [[arora2017generalization]], [[zhang2017discrimination]] and [[ji2018minimax]] supply the upper bound side for the empirical estimate when both distributions are sampled freely; the lower bounds of [[ji2018minimax]] and the memorization argument of [[gulrajani2020towards]] supply the two ways an answer could go: an estimator's rate, or a construction of two distributions that a class of that size cannot tell apart.

What the known results leave out is the phrase "trained alongside": the source of the discriminator during training is missing from every theorem above. The bounds of [[arora2017generalization]] and [[zhang2017discrimination]] treat the discriminator class uniformly, so they already cover a discriminator chosen after seeing the sample, but they bound an estimate of a fixed distance or the excess of a generator chosen by empirical minimization; they do not model a discriminator that is updated against the generator or ask whether its decision boundary on fresh examples separates the two distributions. The minimax bounds of [[ji2018minimax]] are for fresh samples from both distributions and for a fixed network class; they do not apply when one of the distributions is the empirical distribution on which the discriminator was fitted, or when the discriminator changes with the generator across iterations. The sensitivity bound of [[gulrajani2020towards]] is a necessary condition for an evaluation metric to require generalization, not a sufficient sample complexity for detecting a gap with a learned discriminator.

A solution would also have to specify the architecture dependence beyond the parameter count. The fresh-sample bounds depend on the parameter-Lipschitz constant $J$ and the measuring function's Lipschitz constant $\kappa_\psi$ in [[arora2017generalization]], on the Rademacher complexity in [[zhang2017discrimination]], and on the product of layer norm bounds and the activation in [[ji2018minimax]]; the lower bound of [[ji2018minimax]] matches the layer-norm product for ReLU networks but leaves a $\sqrt{L}$ gap. None of these settles how the dimension, depth and weight norms of the discriminator trade against the sample size needed to detect a gap that a trained discriminator cannot see. The open problem is therefore two-sided: the estimation side has rates but not the joint-training model, and the diversity side has an impossibility but not a matching detection procedure.

## Approaches tried

- [[arora2017generalization]]: the first approach to fresh-sample generalization for GANs. It introduced the $\mathcal{F}$-divergence with a measuring function, proved the uniform sample complexity $O(p\Delta^2\log(J\kappa_\psi p/\varepsilon)/\varepsilon^2)$ for a parametric discriminator class, extended the bound to all $K$ generators of a run with $\log K\le p$, and showed that a $p$-parameter discriminator cannot distinguish a distribution from its empirical version with support $\tilde O(p/\varepsilon^2)$ even with many more samples. It stopped at the fresh-sample evaluation bound and the low-capacity impossibility: the low-capacity corollary has no matching procedure that detects the diversity with a larger discriminator or a fresh sample, and the training dynamics are not analyzed.
- [[zhang2017discrimination]]: the Rademacher-complexity approach. It proved that the generalization gap for a generator within $\varepsilon$ of the empirical optimum is bounded by the discriminator class's Rademacher complexity, independent of the generator class, and gave explicit $O((pJ+\Delta\sqrt{\log(1/\delta)})/\sqrt{n})$ rates for parametric Lipschitz discriminators and, assuming zero modeling and optimization error, a slower bounded-Lipschitz rate for one neuron. It stopped at a bound on the evaluation metric of a generator chosen with the empirical objective; it does not model a discriminator trained against the generator and says nothing about how many fresh examples a jointly trained discriminator needs to expose a gap.
- [[ji2018minimax]]: the minimax estimation approach. It proved matching lower and upper bounds of order $\max\{n^{-1/2},m^{-1/2}\}$ times the product of layer norm bounds for the neural net distance from fresh samples of both distributions, for sub-Gaussian and bounded-support classes and ReLU or Lipschitz networks, and left the $\sqrt{L}$ dependence on depth open. It stopped at estimation from independent fresh samples of two fixed distributions; it does not treat the distributional gap between a true distribution and a finite training sample on which a discriminator has been learned.
- [[gulrajani2020towards]]: the evaluation and memorization approach. It proved that a divergence estimable to error $\varepsilon$ from $n$ points is insensitive to replacing a distribution by its empirical version with $n^2$ points, and proposed outperforming training-set memorization as the baseline a useful benchmark must impose. It stopped at a necessary condition and a benchmark construction: it says that small sample complexity makes a metric blind to diversity, but it does not give the sample complexity needed for a learned discriminator to detect the gaps a generator hides.

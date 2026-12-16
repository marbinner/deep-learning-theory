---
type: open-problem
summary: "For two networks with the same limiting kernel, which differences in their finite-width priors survive conditioning on the same examples?"
home: "[[Open problems]]"
prerequisites: ["[[Neural network Gaussian process (definition)]]", "[[Finite-width corrections]]"]
status: open
review: draft
---

> [!open]
> For two networks with the same limiting kernel, which differences in their finite-width priors survive conditioning on the same examples? No paper states this question; the exact marginal priors of finite networks are known at one fixed input, and the joint prior over the outputs at several inputs — the object that conditioning on a training set is built from — is exactly what the sources leave open.

## The question

The hub states the question as: "For two networks with the same limiting kernel, which differences in their finite-width priors survive conditioning on the same examples?" No paper states this question, so no conjecture note states it either; what follows says what is missing for a precise statement, reading "conditioning on the same examples" as conditioning on a training sample $S$.

A finite network with Gaussian weights, linear or ReLU hidden activations and no biases, has at every finite width a prior over its output that is not Gaussian but heavier tailed: the exact results of [[zavatoneveth2021exact]] give the priors of [[The prior of a finite deep linear network is a Meijer G-function|the linear network]] and [[The prior of a finite deep ReLU network is a mixture of linear-network priors|the ReLU network]] in closed form, and [[vladimirova2019understanding]] bound the tails of every unit. The Gaussian prior over the weights thus induces a different, heavier-tailed law over the functions than the one the width tends to, and it is that difference the [[Finite-width corrections]] page is about. Two networks with the same limiting kernel — the same Gaussian process at infinite width, the same NNGP kernel — can still have different finite-width priors: the exact marginal prior at one input of a finite deep linear network depends on the widths only through their differences, so a wide-outer, narrow-bottleneck network has a prior qualitatively more similar to that of a uniformly narrow network than to that of a uniformly wide network (the source's Figure 2), as [[The prior of a finite deep linear network is a Meijer G-function]] records, and [[The distance between a finite random network and its Gaussian process limit falls with width and rises with depth]] measures the distance to the limit empirically.

Conditioning on examples changes the object. The prior of the outputs at a training sample $S = ((x_1, y_1), \dots, (x_n, y_n))$ is the joint law of $(f(x_1), \dots, f(x_n))$, and conditioning on the labels turns it into the posterior. What the question asks is which part of the finite-width difference between two priors is still there after this conditioning: which differences in the joint prior at the training inputs, not in the marginal at a single input, change the posterior, and how much of the heavy-tailedness of the finite-width prior at initialization survives it.

What is missing for a precise statement:

- The joint prior at several inputs is not known in closed form for any finite network beyond two layers. [[zavatoneveth2021exact]] state that their exact marginal priors cover "the prior for a single input example, not the joint prior over the outputs for multiple input examples", and leave the joint prior to future work because their method relies on the rotational invariance that biases and multiple inputs break; [[noci2021precise]] likewise characterize the prior at a single fixed input only.
- "The same limiting kernel" is not a condition any of the sources states. The exact-prior results are about networks whose limits are the NNGP of the same depth and activation, so within their setting two networks with the same limiting kernel differ in widths or in depth scaling, not in the architecture; a comparison across architectures at one kernel is outside every source.
- No source measures how much of a prior difference a conditioning changes. [[zavatoneveth2021exact]] write that knowing the precise prior "would allow one to gain an intuitive understanding of the shape of the posterior for a given likelihood" and leave the dissections of inference to future work; no closed-form posterior is computed anywhere in the three sources.

A precise statement would name a family of networks and a distance between their priors — the law of the outputs on the training inputs, before or after conditioning on the labels — and ask which distances vanish in the limit and which survive.

## What is known

The exact marginal priors of finite networks at one input, all under [[Bias-free Gaussian weights with per-layer variances]] and [[One fixed input example]]:

![[The prior of a finite deep linear network is a Meijer G-function]]

![[The prior of a finite deep ReLU network is a mixture of linear-network priors]]

The tail behaviour of the induced prior, layer by layer and at the output:

![[Units of a finite deep network with Gaussian weights are sub-Weibull with tail parameter half the depth]]

![[The kurtosis of a finite ReLU network output grows exponentially with depth over width]]

The kurtosis result gives the kurtosis of the output at every finite width and depth in the NTK parameterization, $3\,((m+5)/m)^{L-1}$: it grows exponentially with depth over width and falls to the Gaussian value as the width grows at fixed depth. It is exact, not an asymptotic correction.

The sub-Weibull result bounds the whole tail of every unit under a different weight prior, one common variance with biases: the tail parameter is half the layer index and involves no width, and so the prior of the units grows heavier tailed with the depth of the layer.

The three large-width regimes, where the depth is sent to infinity with the width:

![[At depth proportional to the width the output prior tends to a normal log-normal mixture]]

At depth growing slower than the width the output tends to its Gaussian process limit; at depth proportional to the width the moments converge to those of a normal log-normal mixture, whose fit to the distribution is supported empirically only; and when depth outgrows width every even moment of order above the first diverges. So the limit is not always the Gaussian process: what the source proves at depth proportional to the width is the convergence of the moments to those of a normal log-normal mixture, whose kurtosis at $L = \gamma m$ is $3\mathrm{e}^{5\gamma}$, above the Gaussian value $3$; whether the limit law itself is that mixture is the point the source leaves open.

What the sources say about the posterior: [[zavatoneveth2021exact]] show that the perturbative finite-width corrections (the Edgeworth expansions of [[Finite-width corrections]]) are sub-Gaussian and so do not capture the heavy tails of the true prior, and note that tempering the posterior ("cold" posteriors) is an observed phenomenon whose cause is unclear; the exact priors they compute are offered as the tool for such dissections, not as a completed analysis. None of the three sources computes a posterior or conditions on examples; the question's object, the joint prior at several inputs, is named and left open by both exact-prior papers.

```widget
id: wide-network-output-distribution
caption: The density of the output at one input of a random ReLU network with one hidden layer of width $m$, over its random weights, against the standard normal density that [[Wide fully connected networks converge to a Gaussian process]] gives as its limit. The area is a simulation with 4000 random hidden layers of width $m$; the networks in which no hidden unit is on, which put out exactly zero, are left out of it, which is a share $2^{-m}$ of them, as the figure's own description says. At a small width the density has a peak at zero and heavy tails; as the width grows it approaches the bell curve. This is the finite-width prior whose difference from the limit the question asks about; [[The kurtosis of a finite ReLU network output grows exponentially with depth over width]] measures one of its aspects exactly.
```

## What a solution would have to show

A solution would have to state, for two named families of finite networks with the same limiting kernel, which differences in their finite-width priors survive conditioning on the same examples. Concretely, it would have to reach one of the following, or an analogue:

- A characterization of the joint prior of the outputs at several inputs of a finite network — at least for the two-layer case, or for the linear network at arbitrary depth, where the integral over the active subsets of [[The prior of a finite deep ReLU network is a mixture of linear-network priors]] could in principle be carried out input by input without the rotational invariance that ties the one-input case together. Both [[zavatoneveth2021exact]] and [[noci2021precise]] leave this open; without it the question has no object to compute on.
- A statement of which features of the finite-width prior are invisible to conditioning: for instance, whether the bottleneck structure that [[The prior of a finite deep linear network is a Meijer G-function]] shows to matter at one input — the density depends on the widths only through their differences — still matters in the posterior, or whether conditioning on the examples at the inputs fixes the prior up to the labels.
- A bound or an exact formula for the posterior in a solvable case, against which the heavy-tailedness of the prior at initialization — the sub-Weibull tails of [[Units of a finite deep network with Gaussian weights are sub-Weibull with tail parameter half the depth]], the kurtosis of [[The kurtosis of a finite ReLU network output grows exponentially with depth over width]], the non-Gaussian limit of [[At depth proportional to the width the output prior tends to a normal log-normal mixture]] — can be measured for what it does to inference.

What the results above leave out of it: every result is about the marginal at one input, before conditioning; none compares two networks at the same kernel; none says anything about the labels. The gap the sources mark is exactly the gap the question asks about.

## Approaches tried

- **Exact marginal priors at one input.** [[zavatoneveth2021exact]] derive closed-form marginal priors of the output preactivations of finite bias-free networks with Gaussian weights: a Meijer-G density for the deep linear network (any depth, any widths), a mixture of linear-network priors over the active subsets for the deep ReLU network, and closed-form moments of the output norm. How far it went: it unifies the tail bounds and the large-width expansions of the finite-width priors and shows the perturbative corrections miss the heavy tails. Where it stopped: biases and the joint prior over multiple inputs, both of which break the rotational invariance the derivation rests on; the paper leaves both to future work.
- **The same prior as a superposition of Meijer-G densities, and the joint width-depth limits.** [[noci2021precise]] characterize the prior predictive of the finite ReLU network at one input as a superposition of Meijer-G densities indexed by the equivalence classes of active subnetworks, recover the NNGP limit with a convergence proof independent of the ordering of the limits, and extend it to depth growing with the width: Gaussian for depth slower than the width, a normal log-normal mixture at depth proportional to the width, with the kurtosis $3\,((m+5)/m)^{L-1}$ exact at every width and depth. How far it went: every moment of the output at finite width, in closed form. Where it stopped: the identification of the limit law with the mixture is proved only for the moments, and supported empirically for the distribution; the stochastic-process and convolutional settings are left to future work.
- **Tail bounds through the depth.** [[vladimirova2019understanding]] prove that under a Gaussian weight prior with biases and an activation with the extended envelope, every unit's marginal prior is sub-Weibull with optimal tail parameter half its layer index, and interpret the growth as a regularization at the level of units. How far it went: the whole tail of every unit, for any depth and width. Where it stopped: the joint distribution of the units is open by the paper's own account ("a full characterization of the joint distribution of all units remains an open question"), and nothing is said about conditioning.
- **Perturbative corrections.** The Edgeworth expansions that [[Finite-width corrections]] collect were the standard description of the finite-width prior before the exact results; [[zavatoneveth2021exact]] show they do not capture the heavy tails. Empirically, [[matthews2018gaussian]] measure the distance of the finite network to its Gaussian process limit falling with width and rising with depth. Neither approach computes the joint prior at several inputs.

---
type: architecture
summary: "Min-max training of a generator against a discriminator, its optimum at the data distribution, and the instabilities that an optimal discriminator causes."
aliases: [GAN]
home: "[[Architectures]]"
prerequisites: []
review: draft
---

> [!claim]
> A generative adversarial network trains a generator against a discriminator in a minimax game whose global minimum is attained exactly at the data distribution, and what the generator learns is decided through the discriminator: with an optimal discriminator the value is a divergence between distributions, and when the two have disjoint compact supports the gradient of the generator's original objective vanishes as the discriminator approaches the optimum.

A **generative adversarial network** is a generative model that is trained without a likelihood. It pairs a generator, which turns a noise vector into a sample, with a discriminator, which is trained to tell the generator's samples from the data; the generator is then updated to make the discriminator's task harder. The appeal is that samples come from one pass through a network, with no Markov chain and no inference during training, and the price is that the generator's update is a gradient through the discriminator, so what it learns is decided by a game rather than by a single loss ([[goodfellow2014generative]], Section 6). This page states what the pair of networks is, what the game is, and what the theory says about the optimum and about the instabilities. It follows the two papers that set out the framework and its analysis ([[goodfellow2014generative]]; [[arjovsky2017towards]]) and the one that replaces the divergence by a distance ([[arjovsky2017wasserstein]]).

No interactive figure of this wiki plots the quantity that these results are about, so the page shows none.

## Definition

![[Generative adversarial network (definition)]]

The generator is a map from a latent space to the data space, and it carries a distribution with it: the distribution of its samples, written $\mathcal{G}$. The discriminator is a map to $[0,1]$, read as the probability that an input is real. Nothing in the definition fixes the networks: the source takes both to be multilayer perceptrons ([[goodfellow2014generative]], Section 3), while the results below are about the two functions and the distributions they define.

![[Generative adversarial game (definition)]]

The game has a value that the discriminator maximizes and the generator minimizes. Two objectives are in use for the generator: the original one, which is its term in the value, and the non-saturating one, minus the logarithm of the discriminator's output, which the source adopts because the original objective's gradient is small early in training, and says that it has the same fixed point ([[goodfellow2014generative]], Section 3). On a finite sample the expectations become averages over a minibatch, and the source alternates a number of discriminator steps with one generator step (Algorithm 1 of the source).

## What its structure assumes

Four commitments are built into the pair of networks and the game.

- **A discriminator that can be made optimal.** The analysis of the value replaces the discriminator by the one that maximizes it for the current generator. The results on the value below are statements about that discriminator, and the source's convergence proposition makes the replacement an assumption of the algorithm, that at each step the discriminator is allowed to reach its optimum ([[goodfellow2014generative]], Section 4.2).
- **Distributions with densities.** The results on the optimum compare the value with a divergence between two densities, and they assume that the data and the generator both have one ([[The data and the generator have densities]]). The source works in the non-parametric setting of probability density functions with infinite capacity ([[goodfellow2014generative]], Section 4).
- **The generator's distribution can be lower-dimensional.** Nothing in the definition keeps the generator's samples on a set of the same dimension as the data. The second paper's Lemma 1 shows that a generator built from affine maps and pointwise nonlinearities that are rectifiers, leaky rectifiers or smooth and strictly increasing has its image in a countable union of manifolds of dimension at most that of its latent space, so if the latent dimension is below the data's, the generator's support has measure zero; its results are about what happens then, when the supports are disjoint or lie on low-dimensional manifolds, and the discriminator can separate them perfectly ([[arjovsky2017towards]], Section 2).
- **Two networks, one value.** The discriminator's output enters the generator's objective through its gradient, so the generator is not trained on the data directly. The source notes it as a possible statistical advantage over previous modeling frameworks: the generator's parameters are not updated directly with examples but only with gradients that flow through the discriminator ([[goodfellow2014generative]], Section 6).

The architecture is not tied to a task with labels: generation is unsupervised, and the results below name no target function. What the generator should reproduce is the distribution of the data.

## Theory specific to it

**The optimum is the data distribution.** For a fixed generator, the discriminator that maximizes the value has a closed form: it is the ratio of the data density to the sum of the two densities. This is the first of the paper's theoretical results.

![[The optimal discriminator of a generative adversarial network is the density ratio]]

The ratio says that the discriminator's best guess at a point is the share of the data's mass in the total mass there, and that at a point where the two densities are equal it is one half. Substituting it into the value gives the value at the optimal discriminator as a function of the generator alone, and that function is a divergence between the two distributions.

![[The generative adversarial game has its only optimum where the generator reproduces the data]]

The value at the optimum is $-\log 4$ plus twice the Jensen–Shannon divergence, so it is smallest exactly when the two distributions coincide, and the smallest value is $-\log 4$. This is the sense in which the game is a training criterion for the data distribution: in the space of distributions, the only generator that attains the minimum is the data distribution itself. The theorem is about that space. A generator parameterized by a finite network need not be able to represent the data, and then nothing in the theorem says what its best value is; the source says that a multilayer perceptron parameterization introduces multiple critical points in parameter space ([[goodfellow2014generative]], Section 4.2), and its convergence proposition (Proposition 2) is stated under the assumption that the generator and the discriminator have enough capacity, that the discriminator is optimal at every step and that each update improves the value.

**What the discriminator's quality does to the generator's gradient.** The value is a divergence only when the discriminator is optimal. The second paper asks what the generator's update is when the discriminator is near, but not at, the optimum, and its answer depends on whether the two distributions share support.

![[The generator's gradient vanishes as the discriminator approaches its optimum]]

When the supports are disjoint compact sets, an optimal discriminator can be chosen smooth and constant on both, so its gradient is zero on the generator's samples. The gradient of the generator's original objective is then bounded by a constant times the distance of the discriminator from the optimal one, and it goes to zero with that distance. The paper's conclusion is that either the discriminator's updates are inaccurate or the generator's gradient vanishes ([[arjovsky2017towards]], Section 2.2.1); the statement is about a discriminator near the optimum, not about one reached by a particular run.

The non-saturating objective was introduced to avoid that vanishing. The same paper computes what it optimizes.

![[The non-saturating generator gradient is the reverse KL divergence minus twice the Jensen-Shannon divergence]]

With the discriminator fixed at its optimum, the gradient of minus the logarithm of the discriminator's output is the gradient of the reversed Kullback–Leibler divergence minus twice the Jensen–Shannon divergence. The paper notes that the reversed divergence puts a high cost on samples that look fake and a low cost on parts of the data that the generator leaves out ([[arjovsky2017towards]], Section 1), and it says that this explains what is seen in practice, that stabilized GANs produce good-looking samples, and justifies the common conjecture that GANs leave out modes. That reading is the paper's, and its identity is a statement about the gradient at the optimum.

**A distance that does not vanish.** The third paper replaces the divergence by the Wasserstein-1 distance and shows that the replacement is continuous where the divergence is not.

![[The Wasserstein distance is continuous and almost everywhere differentiable in the generator's parameters]]

On a compact data space, the Wasserstein-1 distance from the data to the generator's distribution is continuous in the generator's parameters whenever the generator is continuous in them, and differentiable almost everywhere when it is locally Lipschitz with a finite expected local Lipschitz constant. The paper states that the same is false for the Jensen–Shannon divergence and the Kullback–Leibler divergences, and its Example 1 makes the difference concrete: a family of distributions whose supports are parallel vertical lines, one through the origin and one through a parameter, converges to the data distribution in Wasserstein distance, while its Jensen–Shannon divergence stays at $\log 2$ and its Kullback–Leibler divergences stay infinite for every nonzero parameter ([[arjovsky2017wasserstein]], Section 2). The distance itself is not the training objective: the paper's algorithm maximizes an expectation difference over a family of critics, which is the Kantorovich–Rubinstein dual of the distance, and its Theorem 3 states that the gradient of the distance is minus the expectation of the gradient of the optimal critic through the generator. The continuity above is a statement about the distance, not about the critic that training finds.

**What the theory does not say.** None of these results says that alternating the two updates converges. The value as a function of the generator is minimized at the data distribution in the space of distributions, and the second paper shows that near the optimum the generator's gradient can vanish, and that its other objective's gradient has infinite variance under a noisy optimal discriminator ([[arjovsky2017towards]], Theorem 2.6); but a statement that a particular training run reaches a neighborhood of the optimum is not among them. The papers' evidence about stability is experimental: the first reports samples on MNIST, TFD and CIFAR-10 and says that its likelihood estimate has high variance and does not perform well in high dimensions ([[goodfellow2014generative]], Section 5), the second measures the gradient as a function of the number of discriminator steps on a trained DCGAN ([[arjovsky2017towards]], Figures 2 and 3), and the third reports stable training with a clipped critic ([[arjovsky2017wasserstein]], Section 4).

## Open questions

- **Does the game converge?** The only convergence statement in the framework's paper assumes that the generator and the discriminator have enough capacity, that the discriminator reaches its optimum at every step and that each update of the generator improves the value (Proposition 2 of [[goodfellow2014generative]]). Whether alternating gradient steps on two networks converges, and to what, is not settled by these results; the second paper's instabilities are the reason it is asked.
- **What does a discriminator of bounded capacity optimize?** The value is a divergence only with an optimal discriminator. Which divergence a network of a given size approximates, and how that changes what the generator learns, is not stated by any result on this page: the theorems take the discriminator's optimum as given, and the question of what a restricted discriminator measures is open here.
- **Is mode dropping proved?** The second paper derives the reversed divergence from the non-saturating objective and says that it justifies the common conjecture that GANs leave out modes. That is a reading of the identity together with a common conjecture; no statement on this page proves that a trained generator leaves out modes, and the question of when it does is open.
- **Can the Wasserstein objective be optimized without an optimal critic?** The continuity and differentiability results are about the distance, and the gradient formula (Theorem 3 of [[arjovsky2017wasserstein]]) assumes that the critic attains the supremum over the Lipschitz functions. The paper calls that attainment a strong assumption, and how far training is from it is open.
- **Which objective is stable, and for which distributions?** The game's two objectives have different gradients at the optimum, and the Wasserstein distance is a third criterion. No result on this page compares their behavior as training methods beyond the papers' experiments.

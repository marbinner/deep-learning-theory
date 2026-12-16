---
type: paper
title: "SGD Learns the Conjugate Kernel Class of the Network"
authors: [Amit Daniely]
year: 2017
venue: "Advances in Neural Information Processing Systems 30 (NeurIPS 2017)"
arxiv: "1702.08503"
summary: Proves that stochastic gradient descent on a log-depth network from a rich family of architectures, with the prediction layer initialized at zero, learns a function competitive with the best function of the conjugate kernel space.
review: draft
---

## What it shows

- Defines the conjugate activation `\hat{\sigma}` of an activation `\sigma` by `\hat{\sigma}(\rho) = E_{(X,Y)\sim N_\rho} \sigma(X)\sigma(Y)` (Definition 3) and the compositional kernel `\kappa^\beta_{\mathcal{S}}` of a computation skeleton with bias parameter `\beta` by induction on its nodes (Definition 4); the conjugate kernel class of the network is the kernel space `\mathcal{H}_{\mathcal{S}}` of this kernel, as defined in Daniely, Frostig and Singer (2016).
- Proves that SGD (Algorithm 1) on the `(r,k)`-fold realization `N(\mathcal{S},r,k)` of a skeleton whose activations are `C`-bounded, with learning rate `\eta = \eta'/r` for `\eta' \lesssim \epsilon/(\mathcal{C}'(\mathcal{S}))^2`, `T \gtrsim M^2/(\eta'\epsilon)` steps, replication `r` above an explicit bound in `C`, `T`, `\eta'`, `M`, `\mathcal{C}'(\mathcal{S})`, `\epsilon` and `\delta`, a zero-initialized prediction layer and an arbitrary batch size, reaches with probability at least `1-\delta` over the initial weights a point `\mathbf{w}^t` with expected loss at most `min over \mathbf{h} in \mathcal{H}^k_{\mathcal{S}} with norm at most M of L_D(\mathbf{h}) + \epsilon` (Theorem 1); the same holds for ReLU activations with a bound that depends on the depth only through `\mathcal{C}'(\mathcal{S}) = (\sqrt{32})^{opt(\mathcal{S})} \sqrt{comp(\mathcal{S})}` (Theorem 2). The statement is for a fixed bias parameter `\beta` with `0 \leq \beta \leq 1` in the `\beta`-biased Xavier initialization of the weights; the bias variance `\beta` decides the bias term of the conjugate kernel and so which kernel the guarantee is about.
- Proves that with a randomly initialized prediction layer, `M`-separable data with respect to `\kappa_{\mathcal{S}}`, the logistic loss and the same kind of parameter bounds, SGD reaches 0–1 loss at most `\epsilon` with probability at least `1/4` over the initial weights and the training examples (Theorem 3).
- Derives as corollaries that for fully connected skeletons of depth between `2` and `\log(n)` SGD learns in polynomial time constant-degree polynomials with coefficients bounded by a polynomial in `n` (Corollary 4), and that on the sphere SGD learns any continuous function when the replication and the number of steps are large enough, though not necessarily in polynomial time (Corollary 5).

## Limits

- The guarantee is on the existence of a step `t \in [T]` whose expected loss is competitive with the best bounded-norm function of the kernel space; it is not a guarantee about the last iterate, and the expectation of the loss is over the training examples.
- The bounds on the replication `r` and on the number of steps `T` are polynomial only for skeletons whose depth and degrees make `\mathcal{C}(\mathcal{S})` and `\mathcal{C}'(\mathcal{S})` polynomial in the input dimension, which holds for fully connected and for various log-depth layered skeletons; Corollary 5, learning any continuous function, needs `T` and `r` large enough and is not a polynomial-time guarantee.
- The analysis assumes a fresh batch of examples at every step; with a fixed training set the guarantee is on the training loss, and on the population loss only through standard sample complexity bounds, as Section 3.2 states.
- Weight sharing, standard in convolutional networks, and per-node replication parameters are extensions stated without proof in Section 3.2.
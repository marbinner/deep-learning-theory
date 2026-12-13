---
type: result
summary: "On matrix completion from small starts, a deep linear network of depth three passes plateaus of rank one and two whose matrices agree across random starts, with a spread that falls like the cube of the scale."
rigor: empirical
provenance: original
author: "Claude Opus 5.5 (claude-opus-5-5)"
date: "2026-12-13"
experiment: saddle-to-saddle-deep-linear
assumes: ["[[Deep linear network (definition)]]", "[[Convex cost on the matrix computed by the network]]", "[[Gradient descent (definition)]]", "[[Small initialization of the weights]]"]
supports: ["[[Gradient flow in a deep linear network visits a sequence of saddles of increasing rank]]"]
models: ["[[Deep linear network]]"]
about: ["[[Saddle-to-saddle dynamics]]"]
review: draft
---

Take a [[Deep linear network (definition)|deep linear network]] of depth three whose two hidden layers have $10$ units. It is trained by [[Gradient descent (definition)|gradient descent]] with learning rate $0.05$ on a matrix completion loss, a [[Convex cost on the matrix computed by the network|convex cost on the matrix that it computes]]. The cost is half the sum of the squared errors on $77$ observed entries of a $10 \times 10$ matrix of rank three with singular values $3$, $2$ and $1$. Every weight starts as a standard normal draw times a [[Small initialization of the weights|small scale]] $\alpha$, for $\alpha = 0.01$, $0.003$ and $0.001$ and four random starts at each. Then:

- The rank of the computed matrix, the number of its singular values above $0.1$, rises one at a time: in none of the twelve runs does it rise by two between recordings $20$ steps apart. The loss falls in plateaus, one at each rank from zero to two, before the matrix is completed to a relative error below $0.01$.
- At each plateau the matrix is the same for every start. Take the point of least gradient norm among those of rank one, and among those of rank two. The largest relative distance between the matrices of two starts at that point is $1.3 \times 10^{-5}$ at rank one and $2.8 \times 10^{-5}$ at rank two when $\alpha = 0.001$. From $\alpha = 0.01$ to $\alpha = 0.001$ that spread falls like $\alpha^{2.95}$ at rank one and $\alpha^{2.86}$ at rank two, close to the cube of the scale, which is the depth.
- The matrix at the plateau of rank $k$ is the matrix that a network of depth three and width $k$ reaches when it is trained from an ordinary start of scale $0.5$: the relative distance is $1.8 \times 10^{-5}$ for $k = 1$ and $1.2 \times 10^{-5}$ for $k = 2$.

> [!notation]
> - $\alpha$ — the scale of the initialization: every weight starts as a standard normal draw times $\alpha$.

## Method

The experiment is `saddle-to-saddle-deep-linear`, and its findings are the numbers above.

The matrix to complete is $10 \times 10$, with singular values $3$, $2$ and $1$ and singular vectors from Gram-Schmidt on standard normal draws. Each entry is observed with probability $0.8$, which leaves $77$ of the $100$. The loss is half the sum of the squared errors on the observed entries, as a function of the product of the network's three weight matrices.

Gradient descent with learning rate $0.05$ runs until the loss is below $10^{-6}$ of its value at zero. Every $20$ steps it records the norm of the gradient with respect to all the weights and the singular values of the product, by the Jacobi method on its Gram matrix. The rank is the number of singular values above $0.1$, a tenth of the smallest singular value of the matrix to complete.

For each run and each rank $k = 1, 2$, the plateau of rank $k$ is the recorded point of least gradient norm among those at which the product has rank $k$. The spread at rank $k$ is the largest relative distance between the products of two starts at that point, measured as the Frobenius norm of their difference over the norm of one. The exponent of its fall is the logarithm of the ratio of the spreads at $\alpha = 0.01$ and $\alpha = 0.001$, over the logarithm of $10$.

The narrow networks have depth three and width $k$. They start from standard normal draws times $0.5$, from two seeds each, and are trained for $3000$ units of time with the same learning rate.

## Remarks

- This is what [[Gradient flow in a deep linear network visits a sequence of saddles of increasing rank]] says, on one task, for gradient descent with a small step in place of gradient flow, and at small rather than vanishing scales. The conjecture says that each visited critical point is, up to a rotation of the hidden units, the inclusion of a local minimum of a network of width $k$, and that the limiting path is deterministic. A rotation of the hidden units does not change the matrix that the network computes. So, as the scale vanishes, the matrix at each plateau should not depend on the random start. The spread across starts is what tests this, and it falls with the scale at about the rate $\alpha^3$.
- That the exponent is close to the depth is a measurement and not a derivation. The product of three weight matrices of scale $\alpha$ is of size $\alpha^3$ at the start, and the measured spread falls at that rate.
- The times at which the runs leave each plateau differ from start to start; the conjecture allows this, since its times depend on the start. The source reports one plateau per visited saddle on a matrix completion task with a network of depth four and width $100$ ([[jacot2022saddle]], Figure 1). The experiment here is smaller and adds the comparison across starts and with narrow networks.
- One matrix to complete, one set of observed entries, depth three. With so many observed entries the narrow networks reached the same matrix from every start tried, so the local minimum of width $k$ that the conjecture names is, here, the one that narrow networks find from ordinary starts. With fewer observed entries a narrow network can have several local minima, and the experiment does not say which of them the plateaus would visit.

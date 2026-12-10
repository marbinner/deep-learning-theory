---
type: result
summary: On the three deep-autoencoder benchmarks of Hinton and Salakhutdinov, K-FAC with momentum and an increasing mini-batch made orders of magnitude more progress per iteration than a tuned SGD with momentum, and more progress per second.
rigor: empirical
provenance: published
source: "[[martens2015optimizing]]"
locator: "Section 13, Figures 10 and 11"
assumes: ["[[The deep autoencoder benchmarks of Hinton and Salakhutdinov]]", "[[An l2 penalty on the parameters]]", "[[Sparse initialization of the parameters]]", "[[K-FAC with momentum and an increasing mini-batch]]"]
uses: ["[[Kronecker-factored approximate curvature]]"]
about: ["[[Second-order and natural gradient methods]]"]
review: draft
---

On [[The deep autoencoder benchmarks of Hinton and Salakhutdinov|the three deep-autoencoder benchmarks]] of MNIST, CURVES and FACES, [[Kronecker-factored approximate curvature|K-FAC]] with its momentum technique and an exponentially increasing mini-batch schedule had a per-iteration rate of progress that was orders of magnitude higher than that of a tuned [[Stochastic gradient descent with momentum|SGD with momentum]], and a higher per-second rate of progress despite its more expensive iterations. Without the momentum technique K-FAC was not significantly faster than the baseline, and the block-tridiagonal inverse typically gave a 25% to 40% larger per-iteration progress than the block-diagonal one. The reported quantity is the training reconstruction error, and training adds an $\ell_2$ penalty of coefficient $10^{-5}$ to the objective.

```quote
The results from this second experiment are plotted in Figures 10 and 11. For each problem K-FAC had a per-iteration rate of progress which was orders of magnitude higher than that of the baseline’s (Figure 11), provided that momentum was used, which translated into an overall much higher per-second rate of progress (Figure 10), despite the higher cost of K-FAC’s iterations (due mostly to the much larger mini-batch sizes used).
```

## Method

The benchmark is the three deep autoencoders of [[hintonsalakhutdinov|Hinton and Salakhutdinov (2006)]] on MNIST, CURVES and FACES. Both K-FAC and the baseline use the same sparse initialization, an $\ell_2$ penalty of coefficient $10^{-5}$, and an exponentially decayed iterate average with coefficient $0.99$; the reported quantity is the minimum of the training reconstruction error of the current iterate and of the average. K-FAC uses the block-tridiagonal or block-diagonal approximate inverse Fisher, refreshed once every 20 iterations and for the first 3 iterations, with the momentum technique of the source. The mini-batch size for K-FAC grows exponentially from 1000 so that it reaches the training set size at iteration 500; the baseline uses a fixed mini-batch of 250 on CURVES and 500 on MNIST and FACES. The comparison is on a single machine with one GPU; the reported curves are training error against iterations and against computation time.

## Remarks

- The source reports training reconstruction error, not held-out error, because it is interested in optimization speed rather than generalization.
- The result is about these three autoencoder problems and this implementation, not about deep networks in general; the paper does not report image-classification benchmarks, convolutional architectures or recurrent networks.
- Without the momentum technique and the increasing mini-batch, the advantage over the tuned baseline is not significant, so the finding is about the combination of K-FAC with those two ingredients.
- The source does not report a comparison with Hessian-free optimization; the baseline is SGD with Nesterov momentum.
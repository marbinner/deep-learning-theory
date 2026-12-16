---
type: result
summary: "In constant-width fully connected ReLU networks trained by SGD with Kaiming initialization, the source reports that the maximal initial learning rate exceeds two over the top initial Hessian eigenvalue."
rigor: empirical
provenance: published
source: "[[iyer2023maximal]]"
locator: "Section 4.2, Figure 4, and Appendix D, Figure 10(b)"
assumes: ["[[MNIST]]", "[[CIFAR-10]]", "[[Fashion-MNIST]]", "[[Constant learning rate]]", "[[Kaiming normal initialization of a fully connected ReLU network]]", "[[Stochastic gradient descent (definition)]]"]
unreported: ["objective"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Catapult phase]]"]
review: draft
---

Consider a finite constant-width fully connected ReLU network initialized with [[Kaiming normal initialization of a fully connected ReLU network|Kaiming normal initialization]] and trained from its initialization by SGD with batch size 128 at a [[Constant learning rate|constant learning rate]], with the input layer trained at one hundredth of the rate of the other layers, on MNIST, CIFAR-10 or Fashion-MNIST. Let $\eta^\star$ be the largest constant learning rate at which the network achieves within ten epochs a validation accuracy at least equal to the threshold accuracy of a linear classifier, and let $\lambda_{\max}(H_0)$ be the largest eigenvalue of the Hessian of the training objective at initialization. The source reports that at each architecture it compares, $\eta^\star > 2/\lambda_{\max}(H_0)$.

> [!notation]
> - $\eta^\star$ — the maximal initial learning rate of the source: the largest constant learning rate reaching its threshold validation accuracy within ten epochs.

```quote
It is also worth noting that for each point in the above plots, $\eta^{\ast}$ is clearly greater than $2/\lambda_{1}$. Recall that by definition, the computed $\eta^{\ast}$ ensures that a network initialization performs at least as well as a linear classifier on a given dataset, without diverging. This goes against the established wisdom of “$\eta\leq 2/\lambda_{1}$” for the convergence of SGD, hence supporting the recent lines of work that question this notion.
```

## Method

The source estimates $\eta^\star$ by binary search on the learning rate over five search iterations, training from the same initialization for at most ten epochs for each trial (Section 3.1 and Section 3.2). The experiments use constant-width fully connected ReLU networks of depths from 5 to 30, 25 initializations per architecture, SGD with batch size 128, Kaiming normal initialization, and threshold accuracy $t=0.925$ on MNIST and $t=0.34$ on CIFAR-10 (Section 3.2 and Section 4.2), and $t=0.84$ on Fashion-MNIST with the same setup (Appendix D, Figure 10). The comparison with the initial sharpness uses networks with width/depth ratio 16 and the input layer trained at $\eta^\star\cdot 10^{-2}$ (Section 4.2, Figure 4, and Appendix D, Figure 10(b)); the source's $\lambda_1$ is the largest eigenvalue of the Hessian at initialization, which is written here as $\lambda_{\max}(H_0)$.

## Remarks

- The threshold $\eta^\star$ is defined by achieving a validation-accuracy target within ten epochs, not by the loss remaining bounded indefinitely; the source notes that training at $\eta^\star$ can become unstable later in training (Section 2 and Appendix A). Thus this observation does not measure the maximum recoverable step size, and it is about fully connected networks, not residual networks.
- The source reports a power law between the expected $\eta^\star$ and depth times width with exponent about 0.7 for sufficiently wide networks (Section 4.1), and states that its main experiments use only constant-width fully connected ReLU networks, listing non-constant widths, non-ReLU activations, non-fully connected layers, normalization, batch size and adaptive optimizers as future work (Section 6). Appendix G reports a preliminary ResNet-20 test of learning-rate setups (Figure 13), without a bound relative to the initial Hessian eigenvalue.
- The source's $\lambda_1$ is the top Hessian eigenvalue; it is not the top neural tangent kernel eigenvalue of [[lewkowycz2020large]].

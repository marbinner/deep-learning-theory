---
type: result
summary: "On a small fully connected GAN for the eight-Gaussian ring, simultaneous gradient descent suffers mode collapse, while local symplectic surgery converges to the true distribution."
rigor: empirical
provenance: published
source: "[[mazumdar2019finding]]"
locator: "Section 5.2, Figure 3; Appendix D, Figure 4"
assumes: ["[[Generative adversarial network (definition)]]", "[[Simultaneous gradient descent]]", "[[RMSProp]]", "[[Eight Gaussians on a circle]]", "[[Standard TensorFlow initialization]]"]
shows: ["[[Mode collapse]]"]
unreported: [target, objective]
about: ["[[Mode collapse]]", "[[Generative adversarial networks]]", "[[Min-max optimization]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

Train a fully connected [[Generative adversarial network (definition)|generative adversarial network]] on the [[Eight Gaussians on a circle|eight-Gaussian ring]] with [[Simultaneous gradient descent]] and [[RMSProp]]. Both the generator and the discriminator have four hidden layers of 16 units with tanh activation, and the latent variable is a 16-dimensional Gaussian with mean zero and covariance $0.1 I_{16}$. Starting from the same randomly initialized weights and biases, the source reports that simultaneous gradient descent quickly suffers [[Mode collapse (definition)|mode collapse]], while [[Local symplectic surgery]] converges to the true distribution (Section 5.2, Figure 3). In a further run of Appendix D (Figure 4B), simultaneous gradient descent identifies only five of the eight Gaussians correctly, while local symplectic surgery converges to the correct solution.

```quote
We now train a generative adversarial network with LSS. Both the discriminator and generator are fully connected neural networks with four hidden layers of 16 neurons each. The tanh activation function is used since it satisfies the smoothness assumptions for our functions. For the latent space, we use a 16-dimensional Gaussian with mean zero and covariance $\Sigma=0.1I_{16}$. The ground truth distribution is a mixture of eight Gaussians with their modes uniformly spaced around the unit circle and covariance $\Sigma=1e-4I_{2}$.

[...]

In Figure 3, we show the progression of the generator at $0$, $5000$, $12000$, and $20000$ iterations for a GAN initialized with the same weights and biases and then trained with A. simGD and B. LSS. We can see empirically that, in this example, LSS converges to the true distribution while simGD quickly suffers mode collapse, showing how the adjusted dynamics can lead to convergence to better equilibria. Further numerical experiments are shown in Appendix D.
```

## Method

The experiment trains a small [[Generative adversarial network (definition)|GAN]] to learn the [[Eight Gaussians on a circle|eight-Gaussian ring]], a mixture of eight two-dimensional Gaussians with means uniformly spaced around the unit circle and covariance $10^{-4}I_2$ (Section 5.2 and Appendix D of [[mazumdar2019finding]]). The generator and discriminator are fully connected networks with four hidden layers of 16 neurons each, tanh activations, and a 16-dimensional Gaussian latent variable with mean zero and covariance $0.1 I_{16}$. Both methods start from the same randomly initialized weights and biases, drawn with standard TensorFlow initializations ([[Standard TensorFlow initialization]]). The source uses RMSProp with step size $2\times10^{-4}$ for the simultaneous updates of the generator and discriminator and a batch size of $128$, and reports the generator at $0$, $5000$, $12000$ and $20000$ iterations (Figure 3). For local symplectic surgery, it uses RMSProp with step size $2\times10^{-4}$ for the adjustment and $1\times10^{-5}$ for the fast variables, with damping coefficient $0.001$; Appendix D reports a further run from another initialization in which simultaneous gradient descent identifies five of the eight Gaussians while local symplectic surgery converges. The source's numerical comparisons are visual, not a table of mode counts over many random seeds.

## Remarks

- The finding is an observation about one small architecture on one synthetic distribution and a small number of initializations, not a theorem that simultaneous gradient descent always collapses or that local symplectic surgery always converges.
- The source's explanation is the one in [[The local symplectic surgery dynamics have the differential Nash equilibria as their only attracting equilibria]]: its adjustment moves the dynamics away from non-Nash critical points, while simultaneous gradient descent can be attracted to them. The experiment illustrates this on a game with a known target distribution.
- The source adds that a faster convergence rate is not necessarily better in this setting, because a method may converge quickly to a non-Nash equilibrium while a slower method reaches a better solution (Section 5.2).

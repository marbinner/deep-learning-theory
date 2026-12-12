---
type: paper
title: "Improved Training of Wasserstein GANs"
authors: [Ishaan Gulrajani, Faruk Ahmed, Martin Arjovsky, Vincent Dumoulin, Aaron Courville]
year: 2017
venue: "Advances in Neural Information Processing Systems 30 (NIPS 2017)"
arxiv: "1704.00028"
summary: Proposes the gradient penalty for Wasserstein GANs, a penalty on the deviation of the critic's gradient norm from one, which trains a wide variety of GAN architectures stably.
review: draft
---

## What it shows

- The gradient penalty: a critic is trained on the Wasserstein loss plus $\lambda$ times the expected squared deviation of the norm of its gradient with respect to its input from one, at points sampled uniformly on the straight lines between real and generated samples, with $\lambda = 10$ in all experiments (Section 4, Eq. (3)).
- An optimal critic of the Wasserstein objective on a compact metric space is 1-Lipschitz and has gradient norm one almost everywhere under the data and generator distributions, and its gradient along the line between a coupled pair of points is the unit vector towards the data point (Proposition 1 and Corollary 1, proved in Appendix A). The paper uses this to motivate penalizing the deviation from one on both sides rather than only above one (Section 4).
- On 200 randomly sampled DCGAN-like architectures trained on $32 \times 32$ ImageNet, WGAN-GP succeeded on many architectures that the standard GAN objective did not: at a minimum Inception score of 5.0, 147 architectures succeeded only with WGAN-GP, 42 with both and 11 with neither (Table 2).
- On LSUN bedrooms, six architectures, including a 101-layer ResNet generator and critic, were trained with one set of hyperparameters; the paper reports that for every other method it compared, some of the architectures were unstable or suffered from mode collapse (Section 5.2).
- An unsupervised ResNet on CIFAR-10 reaches an Inception score of $7.86 \pm 0.07$, and with label information $8.42 \pm 0.10$ (Table 3), and a character-level language model on the [[One Billion Word Benchmark|Google Billion Word dataset]] is trained with a continuous generator and no discrete sampling step (Section 5.5).

## Limits

- The penalty is evaluated only on the sampled straight lines, not everywhere, and the paper says that enforcing the unit gradient norm there "seems sufficient" and works experimentally; it does not prove that the trained critic is 1-Lipschitz (Section 4).
- The gradient of the penalized objective involves second derivatives of the activations. For ReLU and other nonsmooth activations it is undefined on a set of measure zero and the objective may not be continuous in the parameters, so gradient descent is not guaranteed to succeed; the paper reports that it could not train networks with ELU activations (Appendix D).
- The comparison of the two-sided with the one-sided penalty is not statistically significant at $p < 0.05$: the two-sided version scored higher on 100 of 174 architectures, the one-sided on 77 (Appendix C).
- The experiments are image generation at small scale and a character-level language model; the paper states no theorem that training converges or that the penalty yields the optimal critic.

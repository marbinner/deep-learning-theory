---
type: result
summary: In the gradient-flow regime, switching from SGD to full-batch gradient descent makes the gradient's alignment with the dominant Hessian subspace disappear quickly, and switching back to SGD makes it reappear.
rigor: empirical
provenance: published
source: "[[song2024does]]"
locator: "Section 4.1, Phenomenon 3, Appendix D.1 and D.4"
assumes: ["[[MNIST-5k]]", "[[CIFAR10-5k]]", "[[SST2-1k]]", "[[Mean squared error]]", "[[Stochastic gradient descent (definition)]]", "[[Gradient descent (definition)]]", "[[The optimizer is in the gradient-flow regime]]"]
unreported: [initialization]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]", "[[Transformers]]"]
about: ["[[Effective dimension of the training trajectory]]"]
review: draft
---

In the gradient-flow (GF) regime, where the sharpness is below the maximum stable sharpness and training closely follows gradient flow, the alignment of the gradient with the top-$k$ Hessian subspace that SGD shows is not present under full-batch [[Gradient descent (definition)|gradient descent]]. In the switch experiment on a [[multilayer perceptron]] trained on [[MNIST-5k]] (Section 4.1, Figures 4 and 5), switching from SGD to GD after the alignment has appeared makes the alignment quickly disappear, and switching from GD back to SGD makes it quickly reappear. Training with GD from scratch in the GF regime on [[MNIST-5k]], [[CIFAR10-5k]] and [[SST2-1k]] likewise keeps the gradient aligned with the bulk subspace rather than the dominant one (Appendix D.1). The paper also reports that, on a multilayer perceptron trained on MNIST-5k, increasing the scale of injected Gaussian noise or decreasing the SGD batch size increases the alignment (Appendix D.4).

```quote
In the GF reigme, the alignment between the gradient and the dominant subspace quickly disappears when switching the optimizer from SGD to GD.
Moreover, the alignment quickly reappears when switching GD back to SGD. Hence, the spurious alignment is mainly due to the stochastic noise of SGD.
```

## Method

The switch experiments train the MLP of Appendix B on MNIST-5k with SGD in the GF regime, switch to full-batch GD at step $20{,}000$ (Figure 4) or switch from GD to SGD (Figure 5), and plot the fraction of the gradient in the dominant subspace against step (Section 4.1 and Appendix D.3). Appendix D.1 trains GD from scratch with the same learning rate and initialization as Figure 3 on the MLP, CNN and Transformer and measures the same fraction; Appendix D.4 varies the noise scale of noisy gradient descent over $\{0.01, 0.05, 0.1\}$ and the SGD batch size over $\{50, 100, 500, 1000, 5000\}$. The paper explains the behavior with an ill-conditioned quadratic model in Section 4.2.

## Remarks

- The quote states the behavior in the GF regime; the paper separately treats the edge-of-stability regime in Section 5.1, where it attributes alignment to self-stabilization rather than to stochastic noise.
- The result is about the alignment of the gradient, not about test accuracy; the paper says that GD and SGD trajectories closely track each other despite their different alignment fractions (Section D.2).

---
type: paper
title: "Transformers Can Learn Multiclass Classification In-Context: Isotropy Governs Generalization"
authors: [Daehan Yoon, Chulhee Yun]
year: 2026
venue: "Advances in Neural Information Processing Systems (NeurIPS 2026), accepted"
arxiv: "2612.12209"
summary: Generalization bounds for a linear self-attention model of multiclass in-context classification, with the stable rank of the class-center spectrum governing the error and label imbalance biasing predictions toward majority classes.
review: draft
---

## What it shows

- Introduces a spectral data-generation procedure for multiclass in-context classification ([[Spectral in-context classification task]]): the class-center matrix has a prescribed singular spectrum, with the singular vector matrices drawn independently and uniformly from the orthogonal groups, so the anisotropy of the class centers is a control.
- Assumes the stable rank of the training class-center spectrum is of order $K$ (Assumption 2.2), its top singular value is large (Assumption 2.3) and the dimension and number of classes are not too small (Assumption 2.4); under an assumption on the gradient-descent multipliers (Assumption B.2) and the realizability of the training tasks (Assumption B.1, which holds with high probability under Assumptions 2.2–2.4), gradient descent on the cross-entropy training loss converges in direction to the max-margin solution of a multiclass attention support vector machine problem (Theorem B.3).
- Theorem 3.1: with a balanced test prompt, the probability that the max-margin classifier scores a wrong class above the true class decays exponentially in a quantity that grows with the [[Stable rank of a matrix|stable rank]] of the test class-center matrix; Corollary 3.2 turns this into a per-label in-context sample complexity that matches the SNR-based lower bound of Appendix A up to logarithmic factors, extending the binary result of Magen and Vardi (2025) to the multiclass setting.
- Theorem 3.3: under test-time label imbalance the error bound toward a class carries an imbalance factor that shrinks when a competing class has many examples — majority-label bias in the bound — and enters multiplicatively with the stable rank, so a larger stable rank makes the bound more robust to imbalance.
- Experiments: on synthetic data from the spectral generator, accuracy of a trained linear self-attention model and of 1-, 3- and 5-layer softmax transformers generally improves with the stable rank of the test class centers at fixed Frobenius norm, and more severe imbalance reduces accuracy on minority-class queries; on WordNet-based word classification with Llama-3.2-1B-Instruct, Qwen2.5-3B-Instruct and Phi-3-mini-4k-instruct, the stable rank of the class-center matrix correlates weakly but significantly positively with accuracy under imbalanced prompts, and negatively with the accuracy drop from balanced to imbalanced prompts.

## Limits

The analysis is for one linear self-attention model with a fixed label-readout block and the combined key-query matrix trained directly, in the limit of small-step gradient descent. The max-margin characterization describes the limiting direction of training, not the model after finitely many steps, and Assumption B.2 is verified only numerically. The guarantee is weak when the number of training tasks is small relative to the dimension, when the stable rank or the signal is low, or under severe imbalance. The experiments are on small synthetic models and on pretrained models at inference, without training them.
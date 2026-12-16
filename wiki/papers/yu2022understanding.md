---
type: paper
title: "Understanding Robust Overfitting of Adversarial Training and Beyond"
authors: [Chaojian Yu, Bo Han, Li Shen, Jun Yu, Chen Gong, Mingming Gong, Tongliang Liu]
year: 2022
venue: "International Conference on Machine Learning (ICML 2022)"
arxiv: "2206.08675"
summary: "Reports that small-loss adversarial training examples, mostly those that enter the small-loss range after the learning-rate decay, cause robust overfitting, and proposes minimum-loss-constrained adversarial training to remove it."
review: draft
---

## What it shows

- Compares the distribution of adversarial training data in loss ranges between weak and strong adversaries: weak adversaries produce mainly small-loss data, while strong adversaries produce a mixture of small-loss and large-loss data; robust overfitting appears only for sufficiently strong adversaries (Section 3.1 and Appendix A).
- In data-ablation experiments on CIFAR-10 with a pre-activation ResNet-18 against an $\ell_\infty$ adversary of radius $8/255$, removing large-loss data before the onset of robust overfitting still leaves robust overfitting, whereas removing small-loss data from the beginning eliminates it (Section 3.2 and Appendix B).
- Separates the small-loss data present before the first learning-rate decay from the small-loss data that enter that range after the decay, and reports that robust overfitting is mainly due to the transformed small-loss adversarial data (Section 3.2, Figure 2(c)).
- Proposes minimum-loss-constrained adversarial training (MLCAT), which raises the loss of small-loss adversarial examples during training, and reports that its two realizations eliminate robust overfitting on CIFAR-10 and SVHN (Sections 3.3, 4 and 5).

## Limits

The paper identifies a category of examples by their loss under the current model rather than a geometric margin, and the loss changes with training. The main experiments train convolutional networks on image classification; the source reports similar data-ablation results on CIFAR-100, SVHN, a Wide ResNet-34-10 and $\ell_2$ perturbations in Appendix B. The paper says the cause it proposes is a mechanism supported by the ablation experiments rather than a theorem.

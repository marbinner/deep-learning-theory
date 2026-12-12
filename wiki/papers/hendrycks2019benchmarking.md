---
type: paper
title: "Benchmarking Neural Network Robustness to Common Corruptions and Perturbations"
authors: [Dan Hendrycks, Thomas Dietterich]
year: 2019
venue: "International Conference on Learning Representations (ICLR) 2019"
arxiv: "1903.12261"
summary: Introduces ImageNet-C, 75 algorithmically generated corruptions of the ImageNet validation images scored by the Corruption Error, and reports that corruption robustness in itself barely changed from AlexNet to ResNet.
review: draft
---

## What it shows

- Introduces ImageNet-C, 15 corruption types from the noise, blur, weather and digital categories, each with five levels of severity, for 75 distinct corruptions, all applied to the ImageNet validation images to test a pre-existing (not ImageNet-C-trained) network (Section 4.1, Figure 1).
- Defines corruption robustness as the average-case performance on a set of corruptions, against the worst-case performance on small, additive, classifier-tailored perturbations (Section 3).
- Defines the Corruption Error, a per-corruption top-1 error summed over the five severities and divided by the AlexNet errors, averaged over the 15 corruptions to the mean Corruption Error (mCE) (Section 4.2).
- Introduces ImageNet-P, perturbation sequences from each ImageNet validation image, scored by the Flip Probability/Flip Rate (mFR) and the Top-5 Distance (mT5D) (Sections 4.1 and 4.2).
- Reports that from AlexNet to ResNet the Relative mCE gets worse, so that "from AlexNet to ResNet, corruption robustness in itself has barely changed" (Section 5.1).
- Reports that classifier instability on perturbations is surprising: a ResNet-18 flips its top-1 prediction between adjacent frames on Scale sequences with probability 15.6% (Section 5.1).
- Reports that histogram equalization (CLAHE), multiscale architectures (Multigrid, MSDNet) and larger feature-aggregating models (DenseNet, ResNeXt) lower the mean Corruption Error, and that larger models also improve perturbation robustness (Section 5.2).
- Reports that Adversarial Logit Pairing, though a bypassed adversarial defence, markedly improves common perturbation robustness (Section 5.2).

## Limits

- The paper states no theorem; every finding is an experiment on the images it generated, scored by its own metrics (Corruption Error and its relatives, Flip Rate, Top-5 Distance).
- The corruptions are algorithmically generated and "common" by the authors' judgement; the paper sets the frequencies of its corruptions and perturbations to approximate the real-world frequency, and it uses AlexNet as the normalising baseline.
- The benchmark is designed for testing a pre-existing network, not for training: "networks should not be trained on these images" (Section 4.1), and training on the corruptions is discouraged (Section 4.2).

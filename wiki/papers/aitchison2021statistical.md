---
type: paper
title: "A statistical theory of cold posteriors in deep neural networks"
authors: [Laurence Aitchison]
year: 2021
venue: "International Conference on Learning Representations (ICLR 2021)"
arxiv: "2008.05912"
summary: "Proposes a generative model of dataset curation in which unanimous agreement of several labellers raises the likelihood to a power, giving a Bayesian account of cold posteriors."
review: draft
---

## What it shows

- Models curation by asking several independent labellers to label each image and keeping an image only when all agree; for a kept image the likelihood is raised to the power of the number of labellers, which is equivalent to tempering the likelihood by the inverse of that number (Sections 3 and 4, Equation (6)).
- Writes down the full likelihood including the event that consensus fails, notes that the equivalence to cold posteriors requires marginalizing over the discarded images and does not hold exactly when they are unknown or the test set is not curated (Section 4).
- On synthetic data from a Gaussian process, the untempered likelihood is optimal when the model is correct; when curated data are trained and tested on single labeller labels while ignoring the discarded points, the optimal tempering constant decreases with the number of labellers (Section 5.1).
- On Galaxy Zoo 2, the cold posterior effect is much stronger on the curated subset than on the uncurated subset (Section 5.2).
- On CIFAR-10H, training on the roughly 50 labels per image reduces the tempering effect by a large amount compared with the single-label CIFAR-10 comparison; adding label noise destroys and eventually reverses the effect (Sections 5.3 and 5.4).

## Limits

- The curation model is deliberately simple: it keeps a point only under unanimous consensus, whereas real benchmarks also filter by image quality and allow partial agreement.
- The exact correspondence requires the distribution of rejected images and the same curation process at test time, so the optimal tempering constant is not exactly the inverse of the number of labellers in practice.
- The paper acknowledges other possible causes of cold-posterior-like effects, including model misspecification and noise in SGLD, and does not claim curation explains every instance.

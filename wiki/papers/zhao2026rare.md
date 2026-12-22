---
type: paper
title: "Rare Gate Disagreements Can Limit Plasticity: When Gradient Flow Mispredicts Finite-Batch SGD"
authors: [Ruoyu Zhao, Mingxuan Zhang, Jianbo Dai, Jiaqi Wu, Chenyu Zhu, Tong Che]
year: 2026
venue: "arXiv preprint"
arxiv: "2610.11475"
summary: Proves for two ReLU units that, after long pretraining on one task, SGD fails for an exponentially long time on a second task that gradient flow learns, since inputs that tell the units apart become rare.
review: draft
---

## What it shows

- A network of two ReLU units is trained on a source task that pulls both units to one direction, and then on a target task that needs them apart. Gradient flow learns the target after a delay that is proportional to the time of pretraining. SGD with a small learning rate, in both phases, fails with high probability for a time that is exponential in the inverse learning rate, once pretraining lasted longer than a multiple of the logarithm of the inverse learning rate: [[After long pretraining SGD fails for exponentially long on a task that gradient flow learns]] (Theorem 1, Corollaries 2 and 3).
- If the same checkpoint is given to both, SGD needs a batch and a number of samples that grow exponentially with the time of pretraining, unless it runs for a number of steps that is exponential in the inverse learning rate: [[From one checkpoint SGD needs a batch exponential in the pretraining time to separate two aligned ReLU units]] (Corollary 5).
- The reason is in the inputs on which one unit is active and the other is not. The population gradient that separates the units comes from these inputs alone (Proposition 4). Their probability is proportional to the angle between the units, which weight decay shrinks exponentially during pretraining. On all other inputs the same linear map acts on both units, and with weight decay it brings them closer on average.
- In simulations with learning rate 0.001, batch size 16 and 64 starts, SGD recovers in 64, 64, 59, 20 and 7 runs after pretraining for the times 0, 100, 200, 300 and 400, and gradient descent on the population loss in all of them. Recovery follows the product of the batch size and the angle divided by the learning rate. In further runs, from a constructed checkpoint, recovery keeps growing with time when weight decay is switched off in the second phase, and noise added to each unit independently brings it back (Appendix 20).

## Limits

- The network has two units and inputs in the plane. The authors say that in a wider network other units may fit the target, so a pair of aligned units need not block learning.
- The starts are a compact set in which the units lie on opposite sides of the source direction. Its probability under a Gaussian draw is just above one per cent.
- Weight decay is part of the setting. Without it the angle would shrink only like the inverse of the pretraining time (Section 1).
- The conditions on the batch and on the number of samples are necessary and not shown to be sufficient.
- The constants, among them the largest learning rate that the theorem allows, are not given as numbers.

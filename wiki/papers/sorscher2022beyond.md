---
type: paper
title: "Beyond neural scaling laws: beating power law scaling via data pruning"
authors: [Ben Sorscher, Robert Geirhos, Shashank Shekhar, Surya Ganguli, Ari S. Morcos]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2206.14486"
summary: Derives a replica theory of margin-based data pruning in the perceptron, predicts exponential scaling with the pruned dataset size, and observes better-than-power-law scaling on ResNets.
review: draft
---

## What it shows

- A replica calculation for the teacher-student perceptron, in which examples are pruned by their margin under a probe student, gives the test error as a function of the initial number of examples, the fraction kept and the angle between the probe and the teacher. With a probe that matches the teacher, the Pareto frontier of test error against the number of retained examples falls at least exponentially.
- At a fixed fraction kept, the improvement is finite: as the initial dataset grows, the test error returns to the power law of random pruning, with the same exponent. The exponential frontier comes from pruning more aggressively as the initial dataset grows.
- The optimal strategy changes with the amount of data: with little initial data the easiest examples should be kept, and with much initial data the hardest. The same shift was observed on a ResNet-18 trained on CIFAR-10 with an EL2N score.
- With an imperfect probe, at angle `theta` to the teacher, the exponential frontier crosses over to a power law at a minimum fraction kept `f_min(theta)`; the smallest fraction that helps is 24 per cent at ten degrees and 46 per cent at twenty.
- On ResNets trained from scratch on SVHN, CIFAR-10 and ImageNet, and on a ViT fine-tuned on CIFAR-10, the test error against the pruned dataset size shows better-than-power-law scaling at the larger initial dataset sizes.
- A benchmark of ten pruning metrics, eight of them supervised, finds that most lose accuracy at 80 per cent of the data, that memorization is the best of the existing metrics, and that class balancing is needed at every pruning level. A self-supervised prototypicality score, at no label cost, matches the best supervised metrics down to 70 to 80 per cent of the data kept.

## Limits

- The analytic theory is a replica calculation for the perceptron, with the probe approximated as a Gaussian vector at a fixed angle to the teacher; the paper says it is asymptotically exact in the high-dimensional limit under that approximation, not proved.
- The improvement requires a high-quality pruning score. At a fixed fraction kept there is no asymptotic gain, and with an imperfect score the gain stops at a minimum fraction.
- The claims on ResNets are observed over the dataset sizes in the experiments; the paper says that better scaling would likely be seen with larger initial datasets, which it did not run.
- The paper reports that training the pruned model for as many iterations as the full one costs as much time, and that the gain in accuracy saturates before the training time matches the full dataset.

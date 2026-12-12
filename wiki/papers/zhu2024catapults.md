---
type: paper
title: "Catapults in SGD: spikes in the training loss and their impact on generalization through feature learning"
authors: [Libin Zhu, Chaoyue Liu, Adityanarayanan Radhakrishnan, Mikhail Belkin]
year: 2024
venue: "ICML 2024"
arxiv: "2306.04815"
summary: Identifies the spikes in the training loss of SGD as catapults, shows they occur in the top eigenspace of the tangent kernel and that each lowers the kernel's spectral norm, and links the number of catapults to generalization.
review: draft
---

## What it shows

- The paper defines catapult dynamics as a drastic increase followed by a fast decrease in the training loss, triggered by a learning rate larger than the critical learning rate $\eta_{\mathrm{crit}} \approx n/\lVert K\rVert_2$ and accompanied by a decreasing tangent kernel norm; the claim is empirical for networks, with the top-eigenspace part proved for quadratic models that approximate wide networks.
- For gradient descent on five-layer fully connected and convolutional networks on CIFAR-10, the loss component in the top-5 eigenspace of the tangent kernel spikes while the rest decreases almost monotonically (Claim 1, empirical for networks; the top eigenspace part is proved for quadratic models in reference [85]).
- The learning rate cannot be arbitrarily large: $\eta_{\max} = 2\eta_{\mathrm{crit}}$ for quadratic models and $\eta_{\max} \approx 6\eta_{\mathrm{crit}}$ for ReLU networks, so only the top few eigendirections satisfy the condition for a catapult, with the top eigenspace of at most $10$ directions in all experiments.
- Multiple catapults can be induced in GD by resetting the learning rate above the current $\eta_{\mathrm{crit}}$ after each catapult, since each catapult lowers $\lVert K\rVert_2$ and raises $\eta_{\mathrm{crit}}$; the final kernel norm is much smaller than a single catapult achieves, and generalization is better.
- In SGD, spikes occur exactly when the learning rate exceeds the critical learning rate of the current batch, $\eta > \eta_{\mathrm{crit}}(X_{\mathrm{batch}})$: the match rate between loss increases and that event is $97.32 \pm 0.45\%$ for a shallow network, $96.17 \pm 1.46\%$ for a five-layer FCN and $94.67 \pm 3.27\%$ for a five-layer CNN (Table 2).
- Each spike in SGD is accompanied by a significant drop in the spectral norm $\lVert K\rVert_2$, and occurs in the top-1 eigendirection of the tangent kernel, while the rest of the loss decreases nearly monotonically; this is reported for five-layer FCNs, five-layer CNNs, Wide ResNets 10-10 and a ViT-4 on CIFAR-10.
- Catapults improve generalization by increasing alignment with the true predictor's average gradient outer product: as the number of catapults increases, AGOP alignment and test performance improve together (GD, by raising the learning rate; SGD, by decreasing the batch size), and the correlation holds across GD, SGD, SGD with momentum, RMSprop, Adagrad, Adadelta and Adam.
- The critical learning rate of a batch is batch dependent, $\eta_{\mathrm{crit}}(X_{\mathrm{batch}}) \approx b/\lVert K(X_{\mathrm{batch}})\rVert_2$: batches with a larger kernel norm have a smaller critical learning rate, so a fixed learning rate triggers a catapult on those batches.

## Limits

- The identification of SGD spikes with catapults is empirical: the paper proves nothing about SGD, and its theoretical anchor is the quadratic models of reference [85], where $\eta_{\max} = 2\eta_{\mathrm{crit}}$.
- The AGOP-alignment account of generalization is a proposal the paper tests by correlation, not a theorem; when the index space is full-rank, which the NTK regime learns well, catapults do not improve test performance as much.
- The experiments measure the mean squared error loss; the networks are trained on subsets of CIFAR-10 (128 points in the batch-size experiments) and on synthetic tasks, with state-of-the-art models substituted for the unavailable true predictors.
- The paper does not study warmup or schedules beyond the observation that the increasing phase of a cyclical schedule induces spikes (Remark 3).
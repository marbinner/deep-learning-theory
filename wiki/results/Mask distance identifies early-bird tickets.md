---
type: result
summary: "On CIFAR-100 with VGG16 and PreResNet101, the normalized mask distance between consecutive channel-pruning masks settles early; five consecutive values below 0.1 mark an early-bird ticket."
rigor: empirical
provenance: published
source: "[[you2020drawing]]"
locator: "Sections 3.3 and 4.2, and Figure 3"
assumes: ["[[CIFAR-100]]", "[[Stochastic gradient descent with momentum]]"]
unreported: [initialization, objective]
architectures: ["[[Convolutional networks]]"]
uses: ["[[Mask distance between ticket masks]]", "[[Channel pruning by batch-normalization scaling factors]]", "[[Early-bird ticket]]"]
quantity: ["[[Mask distance between ticket masks]]"]
about: ["[[Finding a trainable subnetwork early]]", "[[Lottery ticket hypothesis]]"]
review: draft
---

On [[CIFAR-100]] with VGG16 and PreResNet101 trained by [[Stochastic gradient descent with momentum|stochastic gradient descent with momentum]], the linearly normalized pairwise [[Mask distance between ticket masks|mask distance]] between the channel-pruning masks of consecutive epochs changes rapidly at first, changes mildly after about 10 epochs, and is nearly unchanged after about 80 epochs; similar trends appear in the other experiments of the source. The source detects an [[Early-bird ticket|early-bird ticket]] when the last five consecutive normalized mask distances are all below a threshold, with default 0.1 (Section 3.3, Figure 3 and Section 4.2).

```quote
Figure 3 demonstrates fairly consistent behaviors. [...] 2) after $\sim$10 epochs, the off-diagonal elements become “yellow” too, and the color transition becomes smoother from diagonal to off-diagonal, indicating the masks change mildly only after passing this point; 3) after $\!\sim$80 epochs, the mask distances almost remain unchanged across epochs. Similar trends are observed in other plots too. [...] Our observation that the ticket masks quickly become stable and hardly changed in early training stages supports drawing EB tickets. We therefore measure the mask distance between the consecutive epochs, and draw EB tickets when such distance is smaller than a threshold $\epsilon$. Practically, to improve the reliability of EB tickets, we will stop to draw EB tickets when the last five recorded mask distances are all smaller than $\epsilon$, to avoid some irregular fluctuation in early training stages. In Figure 3, the red lines indicate the identification of EB tickets when $\epsilon$ is set to $0.1$.
```

## Method

The source forms a binary channel mask at each pruning epoch by keeping the channels with the largest batch-normalization scaling factors [[Channel pruning by batch-normalization scaling factors|to a target pruning ratio]], computes the Hamming [[Mask distance between ticket masks|mask distance]] between masks from two epochs, and visualizes the $160 \times 160$ pairwise matrix for VGG16 and PreResNet101 on CIFAR-100 after linearly rescaling all entries to $[0,1]$. The detection procedure stores the mask distances between consecutive subnetworks in a first-in-first-out queue of length five and stops at the first epoch whose queue has maximum distance below the threshold, default 0.1 on the normalized scale. The source does not name the loss or initialization distribution, so `objective` and `initialization` are listed as unreported.

## Remarks

- The result is an empirical regularity and a proposed detector, not a guarantee that a ticket drawn when the distances fall below the threshold matches the dense network; that match is reported separately in [[Early-bird tickets match the dense network when retrained from an early checkpoint]] and is tested in Sections 3.1 to 4.3.
- The mask distance is defined for structured channel masks derived from batch-normalization scaling factors; it is not a distance between unstructured weight masks.
- The source reports that the overhead of computing the mask distance is negligible compared to training, for example at most 0.07% of measured energy for VGG16 on CIFAR-10/100 (Section 4.3).

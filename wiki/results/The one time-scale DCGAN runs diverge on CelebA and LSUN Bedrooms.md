---
type: result
summary: On DCGAN runs trained on CelebA and LSUN Bedrooms, every one time-scale run of the original update rule diverges, while the two time-scale update rule reaches a lower and more stable FID.
rigor: empirical
provenance: published
source: "[[heusel2017gans]]"
locator: "Section 5, Table 1, Figures 4 and 5"
assumes: ["[[Generative adversarial network (definition)]]", "[[Adam]]"]
architectures: ["[[Generative adversarial networks]]"]
shows: ["[[Training divergence]]"]
unreported: [data, target, initialization, objective, regime]
review: draft
---

Train a [[Generative adversarial network (definition)|generative adversarial network]] on CelebA or LSUN Bedrooms with the original one time-scale update rule and with the [[Two time-scale update rule]]. On CelebA, the one time-scale run with the generator and discriminator learning rate $5 \times 10^{-4}$ reaches a best FID of $21.4$ at $70$k updates, while the two time-scale run with $b = 10^{-5}$ and $a = 5 \times 10^{-4}$ reaches $12.5$ at $225$k updates; on LSUN Bedrooms all one time-scale DCGAN runs diverge (Section 5 of [[heusel2017gans]], Table 1 and Figures 4 and 5). The same holds on the other datasets the source reports: on CIFAR-10 and SVHN TTUR also reaches a better FID, and with WGAN-GP on CIFAR-10 and LSUN the TTUR updates reach a lower FID than the reference implementation, which the source compares at the same wall-clock time.

```quote
The original training method is faster at the beginning, but TTUR
eventually achieves better performance. DCGAN trained TTUR
reaches constantly a lower FID than the original method and for CelebA and LSUN
Bedrooms all one time-scale runs diverge.
```

## Method

The source trains DCGAN on CelebA, CIFAR-10, SVHN and LSUN Bedrooms and WGAN-GP on the image datasets CIFAR-10 and LSUN and on the One Billion Word language benchmark, reporting the best FID for an optimized number of updates and learning rates, for both the one time-scale update rule and TTUR; Figure 5 shows the mean FID over eight runs with the maximum and minimum around it. For the WGAN-GP image model, the one time-scale update trains the critic five times per generator update and TTUR once, so the source aligns the two by wall-clock time; for the language model the original code trains the critic ten times per generator update and TTUR once.

## Remarks

- This is a comparison of two update rules on the reference implementations; it does not test other ways of balancing the two updates, and the divergence it reports is specific to the one time-scale runs on CelebA and LSUN Bedrooms.
- The divergence is the [[Training divergence]] of the one time-scale runs; the source does not analyze why those runs diverge, only that they do.
- The FID numbers are best values over optimized hyperparameters, not fixed schedules; the comparison is of the best the two rules reach, not of every run.
- The WGAN-GP comparison is a comparison at the same wall-clock time of the reference implementation, which trains the critic five times per generator update on the image model and ten times on the language model, against TTUR, which trains it once; the number of steps of the reference implementation is a property of the original code the source follows, not a balancing the source states as the reason TTUR wins.
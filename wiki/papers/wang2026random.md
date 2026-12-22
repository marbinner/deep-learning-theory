---
type: paper
title: "A Random Matrix Theory Perspective on the Consistency of Diffusion Models"
authors: [Binxu Wang, Jacob A. Zavatone-Veth, Cengiz Pehlevan]
year: 2026
venue: "ICML"
arxiv: "2602.02908"
summary: "Computes how much the optimal linear denoiser depends on its training set, and shows that part of the agreement between image models trained on disjoint sets comes from the mean and covariance that the sets share."
review: draft
---

## What it shows

- A linear denoiser that is optimal for a finite training set acts on average like the linear denoiser of the whole distribution at a larger noise variance. It shrinks the directions of small variance too much (Result 4.1).
- The difference between two training sets is largest in the directions whose variance is close to this larger noise variance. It is larger for noisy inputs that lie far out along directions of large variance, and it falls like $1/n$ when $n$ is large (Result 4.2).
- The same two effects hold for the image that the linear denoiser generates from a given noise (Results 5.1 and 5.2).
- On images, U-Nets and diffusion transformers trained on up to about 1,000 images mostly reproduce them. From 3,000 images on, the generated images are no closer to the training set than to another set, and models trained on two disjoint sets become more alike as the sets grow (Section 6, Figure 5).
- The images of the linear denoiser already agree between two disjoint sets of 30,000 faces, and they predict part of what the networks agree on (Section 3, Figure 1).
- Over a long training run the images of a U-Net first approach those of the linear denoiser and later move away from them, earlier and further when the training set is small (Appendix B.4.7).

## Limits

- The theory is about a linear denoiser at the exact minimum of its loss. There is no training time in it, and nothing is said about how gradient descent gets there.
- A linear denoiser cannot memorize single points, so the theory does not describe the transition from copying to agreement that the networks show (Section 6).
- The mean of the training set is taken to be the true mean, and the equivalents are assumed to hold uniformly enough to integrate over noise levels (Appendix C.1).
- For trained networks the theory predicts which noises lead to larger differences only in part, with a rank correlation of 0.33, and the differences are much larger than predicted (Section 6).

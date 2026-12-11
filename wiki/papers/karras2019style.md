---
type: paper
title: "A Style-Based Generator Architecture for Generative Adversarial Networks"
authors: [Tero Karras, Samuli Laine, Timo Aila]
year: 2019
venue: "Proceedings of the IEEE/CVF Conference on Computer Vision and Pattern Recognition (CVPR) 2019, pp. 4401-4410"
arxiv: "1812.04948"
summary: Introduces a GAN generator that maps the latent code to an intermediate space and applies per-layer styles through adaptive instance normalization, and introduces the FFHQ dataset.
review: draft
---

## What it shows

- Proposes a style-based generator: a mapping network of eight fully connected layers turns the latent code into an intermediate code, learned affine transforms turn it into per-layer styles, and adaptive instance normalization (AdaIN) applies them after each convolution of the synthesis network (Section 2, Eq. 1, Figure 1).
- Reports that the final configuration lowers the Fréchet inception distance from 8.04 for the progressive-GAN baseline to 4.40 on its new FFHQ dataset, and from 7.79 to 5.17 on CelebA-HQ (Table 1), with the FIDs computed from 50,000 images drawn from the training set.
- Adds per-layer Gaussian noise inputs that carry the stochastic variation of an image, and reports that it affects fine detail while leaving identity and pose intact (Sections 3.2 and 3.3, Figures 4 and 5).
- Proposes mixing regularization, which trains on images generated from two latent codes with a random crossover point, and reports better tolerance to mixing several codes at test time (Section 3.1, Table 2).
- Proposes two metrics of disentanglement that need no encoder, perceptual path length and linear separability, and reports that the intermediate space of the style-based generator is more separable than the input space and, with the noise inputs, perceptually more linear (Sections 4.1 and 4.2, Tables 3 and 4).
- Introduces the Flickr-Faces-HQ (FFHQ) dataset: 70,000 high-quality images of human faces at $1024^{2}$ resolution, crawled from Flickr, automatically aligned and cropped, filtered, and released publicly (Appendix A).

## Limits

- The paper states no theorem about the generator or the metrics. Its claims about disentanglement are measurements of the two proposed metrics on its own networks, and the paper notes that the full-path perceptual path length is biased in favour of the input latent space (Section 4.1).
- The FIDs are the lowest encountered over training, not the value at the end, and are computed on 50,000 training images rather than on a held-out set (Table 1 caption).
- The linear separability metric uses auxiliary classifiers trained on CelebA-HQ attributes to label images generated from FFHQ, and the paper reports no check that these labels are accurate on FFHQ (Section 4.2).

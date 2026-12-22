---
type: result
summary: U-Nets and diffusion transformers trained on 10,000 images generate nearly the images of a patch-restricted Bayesian denoiser of the same training set, with a median r-squared of 0.85 to 0.93 at 30 epochs that falls by epoch 400.
rigor: empirical
provenance: published
source: "[[hunt2026exact]]"
locator: "Section 3, Figure 2; Appendix H, Tables 1 and 2"
assumes: ["[[CelebA]]", "[[CIFAR-10]]", "[[MNIST]]", "[[Fashion-MNIST]]", "[[U-Net]]", "[[Denoising score matching]]", "[[AdamW]]"]
uses: ["[[Bayesian information-restricted denoiser]]"]
unreported: [initialization]
architectures: ["[[Diffusion models]]"]
shows: ["[[Generalization of a generative model]]"]
about: ["[[Why diffusion models generalize]]", "[[Generalization and memorization in diffusion models]]"]
review: draft
---

Train a [[U-Net]] with attention layers and a diffusion transformer on each of two disjoint sets of $n = 10^{4}$ images, from [[CelebA]] at two resolutions, [[CIFAR-10]], [[MNIST]] and [[Fashion-MNIST]]. For each set also compute the [[Bayesian information-restricted denoiser]] whose observation is a patch around the pixel, with patch sizes calibrated on held-out images. Start the reverse process of all six models from the same noise.

After 30 epochs the image of a trained network and that of the patch denoiser of the same training set have a median coefficient of determination, over pixels, between 0.847 and 0.929, over the two architectures and five datasets. After 400 epochs it lies between 0.793 and 0.916, and it is lower than at 30 epochs in every case. Early in training the six images are also close to each other, although they come from two disjoint training sets.

```quote
In our experiments on five standard datasets (Celeba32, Celeba64, CIFAR10, FashionMNIST, and MNIST), and two architectures (UNets and DiTs), we find that the agreement between spatially local BIRD theory and early trained diffusion models peaks at values of $r^{2}\approx 0.9$ around $10$ to $30$ epochs of training before slowly declining thereafter. [...] We also show, in this early training regime, both BIRD models and trained architectures exhibit the phenomenon of consistent and robust generalization, where different models trained on disjoint data subsets nevertheless generate the same images when fed the same input noise
```

## Method

The U-Net has four scales with 128, 256, 256 and 512 channels and attention at $16 \times 16$ pixels. The transformer has 12 blocks of dimension 512 on patches of $4 \times 4$ pixels. Both are trained with [[AdamW]] at a learning rate of $2 \times 10^{-4}$ with a cosine schedule and batches of 32, for 400 epochs, to predict the velocity, and the weights of the last five epochs are averaged. The source uses both the velocity and the averaging to steady the images early in training, which otherwise oscillate. Images are generated in 100 steps from the networks and 20 from the patch denoiser. The median over pixels is averaged over 100 noise samples and four trained models. On CIFAR-10 the patch denoiser also uses the translation of patches (Appendix H of the source).

## Remarks

- **What is learned.** The networks are trained in full, on a fixed training set, and the time is that of training. The source does not measure whether their features move. The patch denoiser itself is not trained.
- The agreement is measured image by image. It is not a distance between distributions.
- The decline is not in itself a sign of memorization. In the source's Figure 14 the samples of transformers trained for 300 epochs are more coherent over long distances, and those of the two training sets still agree.
- The epochs refer to sets of 10,000 images. The source expects fewer epochs on larger sets.

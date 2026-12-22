---
type: result
summary: For U-Nets trained on CelebA faces, the generated faces become good after a number of steps that does not depend on n, and copying starts after a number of steps proportional to n. Both fall as the inverse of the width.
rigor: empirical
provenance: published
source: "[[bonnaire2025why]]"
locator: "Section 2, Figures 2 and 3; Appendix A, Figure 7"
assumes: ["[[CelebA]]", "[[U-Net]]", "[[Denoising score matching]]", "[[Stochastic gradient descent with momentum]]", "[[Adam]]", "[[Full-batch training]]", "[[The dataset is far smaller than the model]]"]
uses: ["[[Memorization ratio]]"]
unreported: [initialization]
architectures: ["[[Diffusion models]]"]
shows: ["[[Memorization of the training set]]"]
quantity: "[[Memorization ratio]]"
about: ["[[Why diffusion models generalize]]", "[[Generalization and memorization in diffusion models]]", "[[Early stopping]]"]
review: draft
---

Train a [[U-Net]] with four million parameters on $n$ grayscale [[CelebA]] faces of $32 \times 32$ pixels, by [[denoising score matching]] and [[stochastic gradient descent with momentum]]. Keep the network and the learning rate fixed and change only $n$.

- **Learning.** The quality of the generated faces, measured by the Fréchet inception distance, improves for about $100{,}000$ steps, for every $n$. After that the distance stays flat, also while the network starts to copy.
- **Copying.** The [[memorization ratio]] is zero up to a later time that is proportional to $n$, at about $300\, n$ steps. It rises after that.
- **Loss.** The training and the test loss are nearly equal at first. They separate at a time that is also proportional to $n$, somewhat before copying starts.

Stopped between the two times, the network generates new faces. The interval opens at a few hundred training images and then widens linearly with $n$. For networks of base width 16, 32 and 64, the learning time and the copying time both fall as the inverse of the width, so the size at which the interval opens hardly depends on the width.

```quote
First, the FID quickly decreases to reach a minimum value on a timescale $\tau_{\mathrm{gen}}$ ($\approx 100$K) that does not depend on $n$. [...] $f_{\mathrm{mem}}(\tau)$ is zero until a later time $\tau_{\mathrm{mem}}$ after which it increases, clearly signaling the entrance into a memorization regime [...] making all curves collapse and increase at around $\tau/n\approx 300$, showing that $\tau_{\mathrm{mem}}\propto n$, and demonstrating the existence of a generalization window for $\tau\in\left[\tau_{\mathrm{gen}},\tau_{\mathrm{mem}}\right]$ that widens linearly with $n$
[...]
Panels B and D show that the two characteristic timescales simply scale as $\tau_{\mathrm{gen}}\propto W^{-1}$ and $\tau_{\mathrm{mem}}\propto nW^{-1}$.
```

## Method

One network predicts the noise at all diffusion times. It has three resolutions and attention at the coarser ones. The learning rate is 0.01, the momentum 0.95 and the batch the smaller of $n$ and 512. Copies are followed for $n$ from 512 to 4,096 and the losses up to $n = 32{,}768$. The widths are compared at $n = 256$, 512 and 1,024. By the appendix a run has at least two million steps, and the run with the largest $n$ has eleven million. The losses are taken at the diffusion time 0.01, on the training set and on 2,048 other images. At 40 times during training the source generates 10,000 images with a deterministic sampler and compares them with 10,000 test images. The copying law is read from curves of the memorization ratio that fall on one another when time is divided by $n$. Another threshold for a copy, $1/2$ or $1/4$ in place of $1/3$, does not change it.

Two variations test the cause (Appendix A). With full-batch updates, for $n$ from 128 to 512, each example is used once at every step, and the copying time is still proportional to $n$. With [[Adam]], at base width 64 and $n$ up to 8,192, the same two phases and the same law appear after far fewer steps.

## Remarks

- **What is learned.** The network is trained in full, so its features change. The training set is fixed and used again and again. The times are numbers of training steps, and the statement covers the runs and not longer training.
- The full-batch runs rule out one simple reading, in which a larger set is copied later only because each example is seen less often.
- At $n = 1{,}024$ and 1.62 million steps a large part of the samples are copies: 34% by Figures 2 and 6 of the source, 47% by the text of its Appendix A. The final fraction depends on $n$ and on the length of the run.
- If the training set is large for the size of the network, no copies appear within two million steps. The source reads this as a second kind of regularization, by the limited capacity of the network. The size of the training set at which it sets in grows with the number of parameters, from a few hundred images to nearly 3,000 at 16 million parameters (Section 2, Figure 3, right).
- [[Memorization of a diffusion model falls as the training set grows]] counts training in passes over the data. A number of steps proportional to $n$ is a fixed number of passes at a fixed batch size, so the law here does not by itself account for a memorization ratio that falls with $n$ at a fixed number of passes.
- The same two times appear in a small residual network trained on a mixture of two Gaussians in eight dimensions, where the quality is measured by the divergence from the true distribution (Appendix B). There the source calls the dependence of the learning time on the width inconclusive.
- The quality alone does not show the copying here. In [[Diffusion models of images and of text start copying after a number of steps roughly proportional to the size of the training set]] the same distance, taken to all of CIFAR-10, gets worse once the losses have separated.

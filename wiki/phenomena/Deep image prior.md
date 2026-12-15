---
type: phenomenon
summary: "An untrained convolutional network fitted to one corrupted image reproduces the clean image before it reproduces the corruption."
home: "[[Phenomena]]"
prerequisites: ["[[Convolutional networks]]", "[[Image restoration task]]"]
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> An untrained convolutional generator fitted to a single degraded image reaches a natural-looking image, and the same image with noise, much sooner than it fits noise, so its architecture acts as a handcrafted image prior ([[ulyanov2020deep]]).

**Deep image prior** is the observation and method of [[ulyanov2020deep]]: take a convolutional generator with randomly initialized weights, fix its random input tensor, and fit its parameters to one corrupted image by minimizing a task-dependent data term. The network is never trained on a dataset of images. The finding matters because it separates the prior contributed by the architecture of a generator from the prior learned from images, and because it turns that architectural prior into a method for denoising, super-resolution, inpainting and other inverse problems.

## The phenomenon

[[ulyanov2020deep]] applies the procedure to several image reconstruction tasks with no training on a dataset. In denoising, the generator fitted to a noisy image reaches PSNR close to established non-learned denoisers on additive noise of strength $25$ and above CBM3D on a benchmark of real-world noise.

![[The deep image prior denoises images competitively with non-learned methods]]

In single-image super-resolution, the fitted generator improves on non-trained methods such as bicubic upsampling on the Set5 and Set14 benchmarks, while remaining below learning-based networks; the source also reports that it avoids the ringing artifacts of pixel optimization and the cartoon appearance of a total variation prior ([[ulyanov2020deep]], Section 3.2).

![[Deep image prior super-resolution improves on non-learned methods]]

The source reports further applications of the same procedure: inpainting text and missing regions, inverting the representations of a trained classifier (natural pre-image), activation maximization, enhancement of fine details, and reconstruction from a flash-no-flash image pair ([[ulyanov2020deep]], Sections 3.3 to 3.7).

## The smallest model that shows it

The source isolates the effect in the basic reconstruction problem: a generator fitted to a single target image by minimizing the squared distance between its output and that target. It compares four targets, a natural image, the same image with additive noise, the same image with its pixels randomly permuted, and white noise. The optimization is much faster for the natural image and the noisy natural image than for the scrambled image and white noise, although the parametrization can eventually fit noise as well ([[ulyanov2020deep]], Section 2.1 and Figure 4).

![[An untrained convolutional generator fits natural images before noise]]

This is an empirical comparison, not a theorem about a small solvable model; [[ulyanov2020deep]] gives no closed-form analysis of the optimization. The source summarizes the behaviour as a parametrization that offers high impedance to noise and low impedance to signal, and uses a limited number of iterations to keep the solution near the random initialization.

## Explanations

[[ulyanov2020deep]] offers no proof of why the architecture favours natural images. Its interpretation is that fitting the generator is a reparametrization of the image that acts like an implicit regularizer: images that a convolutional network with weights not too far from initialization can produce have low cost, and other images high cost. The paper also describes the network as resisting bad solutions and descending more quickly towards naturally-looking images.

For the origin of the prior, the source says it speculates that applying convolutional operations across the visual field imposes a stationarity and self-similarity on the generated images, and that hourglass architectures with skip connections impose self-similarity at several scales, which is what makes the corresponding priors suitable for natural images ([[ulyanov2020deep]], Section 6). The paper notes that the choice of architecture has a strong effect on the results.

## How robust is it?

The effect and its use are reported across several architectures and tasks by [[ulyanov2020deep]], but the same paper reports that the architecture changes the results strongly: on a real-noise denoising benchmark an hourglass generator outperforms a U-Net and a ResNet, and in inpainting deeper generators with fewer skip connections do better.

![[Different generator architectures impose different deep image priors]]

The source reports the reconstruction on several tasks, including denoising, super-resolution, inpainting, natural pre-image and activation maximization, and says that a wide range of hyperparameters and architectures give acceptable results. It also states limits: the method is slower than a feed-forward network trained for the same task, remains below problem-specific trained methods on super-resolution, and is not expected to work for large-hole inpainting that requires semantic knowledge of the missing content ([[ulyanov2020deep]], Sections 3.2, 3.3 and 6).

## What is not understood

The source states that it does not know why the prior emerges and fits the structure of natural images so well; its explanation by convolution and self-similarity is explicitly a speculation ([[ulyanov2020deep]], Section 6). The prior is implicit and does not define a proper probability distribution on images: the paper calls its random visualizations loose “samples” from the prior (Section 2.2). The source also reports that the optimization process tends to destabilize as the loss falls, and that it returns to previous parameters when the loss jumps by more than a threshold (Section 4).

The source gives no theory of what property of a convolutional architecture produces the noise impedance, how the number of optimization iterations and early stopping shape the recovered image, or how the behaviour relates to other biases of networks. [[ulyanov2020deep]] reports that reconstruction starts from coarse low-frequency details and moves to fine high-frequency details and noise (Section 3.6), and uses a stopping point to extract details for enhancement, but gives no theory of that order.

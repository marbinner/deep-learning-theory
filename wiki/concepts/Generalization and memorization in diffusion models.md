---
type: concept
summary: "When a diffusion model reproduces its training set and when it generates new samples, and what theory says about the difference."
home: "[[Architectures]]"
prerequisites: ["[[Score matching]]", "[[Diffusion models]]"]
frameworks: []
models: []
architectures: ["[[Diffusion models]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> The minimizer of the denoising objective of a diffusion model reproduces its training set, and a trained model generates new samples when its training set is large enough that it does not reach that minimizer, in the experiments reported here — except when the target is changed, as when each training image is given its own class label.

**Generalization and memorization in diffusion models** is the question of whether a diffusion model learns the distribution its training images were drawn from, or only the images themselves. It matters for what a generated sample means and for privacy: a model that reproduces its training set can emit an image that was in it. The question also separates two things that are easy to confuse. The objective of a diffusion model has an optimum that is known in closed form, and that optimum memorizes; a trained network need not be at the optimum, and whether it generalizes is a question about its inductive bias, its capacity, the size of its training set and the target it is asked to model ([[gu2025memorization]]; [[kadkhodaie2024generalization]]).

## Intuition

A diffusion model learns the score of the distribution of images corrupted by Gaussian noise, at every noise level, and generates by reversing the corruption. At a high noise level the score is nearly that of a Gaussian and carries little information about individual images. At a low noise level it is the gradient of the log-density of the images themselves, and this is where the difference between learning the distribution and remembering the sample appears ([[kadkhodaie2024generalization]]; [[gu2025memorization]]).

The training objective asks the denoiser for the conditional mean of the clean image given a noisy copy. If the training set is the only thing the model knows, the conditional mean is an average of training images, weighted by how close each is to the noisy input. As the noise falls, the weights concentrate on the nearest training image, and the denoiser returns that image. The reverse process then generates a training image. This is the mechanism behind the closed-form optimum: with a finite sample and unlimited capacity, the best denoiser for the objective is the one that memorizes ([[gu2025memorization]]).

A trained network need not be that optimum. The objective is non-convex in the parameters, the capacity is finite, and training stops after finitely many steps. What the network learns instead is a function shaped by its architecture: [[kadkhodaie2024generalization]] find that the Jacobian of a trained denoiser is approximately diagonal in a basis of harmonic functions adapted to the contours and smooth regions of the image, and that the coefficients of a clean image are sparse in that basis. On a large training set, two networks trained on disjoint subsets of the data learn nearly the same function in that basis, so the particular training images stop mattering. On a small set, they learn different functions, each close to its own training images.

## The smallest model that shows it

Take a training set of one image. The conditional mean of the clean image given any noisy copy is that image, because there is nothing else in the empirical distribution. The optimal denoiser returns it for every input, and the reverse process generates it. This is the case $n = 1$ of [[The optimal denoising score reproduces the training set]], the smallest case in which the optimum memorizes; [[kadkhodaie2024generalization]] report the same at a training set of one image on CelebA, where the denoiser essentially memorizes the single training image (Figure 1).

Take two images. The conditional mean is a weighted average of the two, with weights that depend on the noisy input. At a high noise level the weights are nearly equal, and the denoiser returns a blend of the two. At a low noise level the weight of the nearer image dominates, and the denoiser returns that image. The reverse process therefore ends at one of the two training images, and which one it ends at depends on the noise trajectory. The same argument applies to any finite set: the optimum is a softmax over the training images, scaled by the forward process, whose temperature falls with the noise level, so the reverse process leads to the empirical distribution and the optimal score can only produce samples that replicate the training data ([[gu2025memorization]]).

The two papers describe the difference in different terms. [[gu2025memorization]] says that the optimum of the objective is the empirical distribution and that a trained model need not reach it. [[kadkhodaie2024generalization]] finds that a trained denoiser is biased towards a geometry-adaptive harmonic basis, which it argues is well aligned with photographic images. Neither paper derives the transition from the architecture.

## Formal statement

The first statement is the theory. It says that the optimum of the denoising objective is the score of the noised empirical distribution, so the model that reaches the optimum reproduces its training set ([[gu2025memorization]]).

![[The optimal denoising score reproduces the training set]]

The statement is about the minimizer, not about a network trained by gradient descent. It holds at every finite sample size. It is the reason a diffusion model can memorize at all: memorization is not a failure of the objective, it is what the objective asks for when the model is expressive enough ([[gu2025memorization]]).

The second statement is the empirical counterpart. At a large enough training set, two models trained on disjoint subsets of the data learn nearly the same score and generate nearly the same samples, and those samples are not copies of their training images ([[kadkhodaie2024generalization]]).

![[Denoisers trained on disjoint subsets learn the same model at a large sample size]]

This is a stronger demonstration of convergence than comparing average training and test performance, because it asks whether the learned function depends on the particular sample at all. The source calls the agreement of the two models a vanishing model variance ([[kadkhodaie2024generalization]]).

The third statement measures how the memorization of a trained model falls as the training set grows ([[gu2025memorization]]).

![[Memorization of a diffusion model falls as the training set grows]]

The fourth statement shows that the target can push a model back to memorization even when the training set is the full CIFAR-10 set. Training an unconditional EDM and a conditional EDM with unique class labels on the full CIFAR-10 set, the memorization ratio is zero for the first and more than $65\%$ for the second, although the label only identifies the image and does not describe its content ([[gu2025memorization]]).

![[Unique class labels trigger memorization of the full CIFAR-10 training set]]

## Evidence and limits

The theory is a derivation, not a convergence theorem. [[gu2025memorization]] derives the minimizer of the denoising score matching objective in Appendix A.1, and says explicitly that the objective is non-convex in the parameters and that reaching the minimizer requires sufficient capacity and is not guaranteed. The statement [[The optimal denoising score reproduces the training set]] should be read with that gap in mind: it describes the optimum, and a trained model can be far from it.

The empirical evidence comes from image models at the sizes the papers could train. [[kadkhodaie2024generalization]] train U-Net denoisers on CelebA and [[LSUN|LSUN]] bedroom images at training-set sizes from $1$ to $10^{5}$, and BF-CNN denoisers on CelebA HQ at $40 \times 40$ at sizes from $1$ to $10^{4}$ and on LSUN bedroom at $32 \times 32$ at $n = 20{,}000$, and report that the transition size depends on the architecture, the image size and the data distribution (Appendix B.2; Appendix B.3 for the BF-CNN; Appendix B.4 for the image size). They do not give a law for the transition. [[gu2025memorization]] train EDM models with the DDPM++ architecture on CIFAR-10 and on [[FFHQ]] downsampled to $64 \times 64$, compare DDPM++ with NCSN++ in the skip-connection experiments on CIFAR-10, and fine-tune Stable Diffusion on Imagenette, and measure the memorization ratio with a nearest-neighbour criterion. They report that data dimension, model width, time embedding, skip connections, training time and conditioning all change the ratio, and that the trends agree under an alternative criterion (Appendix F). Neither paper proves that a trained network converges to a particular function, and neither gives a condition under which a model with a low memorization ratio has learned the true density.

The two papers answer different questions. [[gu2025memorization]] derives the optimum of the objective and measures how far trained models are from it; [[kadkhodaie2024generalization]] measures trained models directly and attributes their agreement to the inductive bias of the architecture. Neither paper derives the transition size from the architecture, the image size and the data distribution.

The memorization ratio is a nearest-neighbour measure with an empirical threshold of $1/3$; it is not a likelihood. The source reports that the trends agree under an alternative criterion (Appendix F) ([[gu2025memorization]]).

## Relation to other ideas

Memorization in diffusion models is not the same as [[Memorization of a dataset (definition)|memorization of a dataset by a classifier]], which says that a model can fit an arbitrary labelling of its inputs. A classifier that fits random labels has enough capacity to interpolate them; a diffusion model that memorizes has an objective whose optimum, used in the reverse process, replicates the empirical distribution. The two phenomena are related through [[Memorization of random labels]], and [[gu2025memorization]] reports that random labels also raise the memorization ratio of a diffusion model. In the diffusion experiment the labels are conditions supplied at generation time; in the classifier experiment the labels are the target that the network fits.

The question bears on the [[Generalization puzzle]]: a model can fit its training set and still generalize. For diffusion models the first half is sharpened, because the objective has a known optimum that fits the sample exactly ([[gu2025memorization]]). The question of why a trained model does not reach that optimum, and what its architecture makes it learn instead, is [[Why diffusion models generalize]] ([[kadkhodaie2024generalization]]).

The objective is [[Score matching]], and the architecture is [[Diffusion models]]. The sampling side is the subject of [[Sampling guarantees for diffusion models]]: an accurate score implies an accurate sampler, but the results here are about which score is learned, not about how well a given score is sampled. The empirical findings also connect to the privacy question that motivates them: a model that reproduces its training set can emit an image from it, which is why the memorization ratio is measured at all ([[gu2025memorization]]).

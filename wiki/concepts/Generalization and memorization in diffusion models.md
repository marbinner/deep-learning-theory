---
type: concept
summary: "When a diffusion model reproduces its training set and when it generates new samples, and what theory says about the difference."
home: "[[Architectures]]"
prerequisites: ["[[Score matching]]", "[[Diffusion models]]"]
frameworks: []
models: []
architectures: ["[[Diffusion models]]"]
explains: []
image: random-features-denoiser-two-times
status: partial
review: draft
---

> [!claim]
> The minimizer of the denoising objective of a diffusion model reproduces its training set, and a trained model generates new samples when its training set is large enough, or its training short enough, that it does not reach that minimizer, in the experiments reported here — except when the target is changed, as when each training image is given its own class label.

**Generalization and memorization in diffusion models** is the question of whether a diffusion model learns the distribution its training images were drawn from, or only the images themselves. It matters for what a generated sample means and for privacy: a model that reproduces its training set can emit an image that was in it. The question also separates two things that are easy to confuse. The objective of a diffusion model has an optimum that is known in closed form, and that optimum memorizes; a trained network need not be at the optimum, and whether it generalizes is a question about its inductive bias, its capacity, the size of its training set and the target it is asked to model ([[gu2025memorization]]; [[kadkhodaie2024generalization]]).

## Intuition

A diffusion model learns the score of the distribution of images corrupted by Gaussian noise, at every noise level, and generates by reversing the corruption: the forward process gradually adds Gaussian noise to a data point and steers its distribution towards a Gaussian, and the reverse process removes it ([[gu2025memorization]]). [[gu2025memorization]] and [[kadkhodaie2024generalization]] both report the difference between learning the distribution and remembering the sample as the training set grows: at a small training set the denoiser performs well on its training images and poorly on new ones, and at a large one the two performances meet ([[kadkhodaie2024generalization]]; [[gu2025memorization]]).

The training objective asks the denoiser for the conditional mean of the clean image given a noisy copy. With a finite training sample the optimum of the objective is a softmax over the training images, scaled by the forward process, whose temperature falls with the noise level; the source shows that the reverse process with this optimum leads towards the empirical distribution and can only produce samples that replicate the training data ([[gu2025memorization]]).

A trained network need not be that optimum. The objective is non-convex in the parameters, the capacity is finite, and training stops after finitely many steps. What the network learns instead is a function shaped by its architecture: [[kadkhodaie2024generalization]] find that the eigenvectors of the Jacobian of a trained denoiser form a basis of harmonic functions adapted to the contours and the smooth regions of the image, in which the denoiser shrinks the coefficients, and that the coefficients of a clean image are sparse in that basis. On a large training set, two networks trained on disjoint subsets of the data learn nearly the same function in that basis, so the particular training images stop mattering. On a small set, they learn different functions, each close to its own training images.

## The smallest model that shows it

Take a training set of one image. The conditional mean of the clean image given any noisy copy is that image, because there is nothing else in the empirical distribution. The optimal denoiser returns it for every input, and the reverse process generates it: this is the case $n = 1$ of [[The optimal denoising score reproduces the training set]]. [[kadkhodaie2024generalization]] report the same at a training set of one image on CelebA, where the denoiser essentially memorizes the single training image, leading to a high test error (Figure 1).

Take two images. The conditional mean is a weighted average of the two, with weights that depend on the noisy input. The source derives the optimum of the objective for any finite sample: it is a softmax over the training images, scaled by the forward process, whose temperature falls with the noise level, so the reverse process leads towards the empirical distribution and the optimal score can only produce samples that replicate the training data ([[gu2025memorization]], Appendix A.1).

The two papers describe the difference in different terms. [[gu2025memorization]] says that the optimum of the objective is the empirical distribution and that a trained model need not reach it. [[kadkhodaie2024generalization]] finds that a trained denoiser is biased towards a geometry-adaptive harmonic basis, which it argues is well aligned with photographic images. Neither paper derives the transition from the architecture.

## Formal statement

The first statement is the theory. It says that the optimum of the denoising objective is the score of the noised empirical distribution, so the model that reaches the optimum reproduces its training set ([[gu2025memorization]]).

![[The optimal denoising score reproduces the training set]]

The statement is about the minimizer, not about a network trained by gradient descent. It holds at every finite sample size. It is the reason a diffusion model can memorize at all: memorization is not a failure of the objective, it is what the objective asks for when the model is expressive enough ([[gu2025memorization]]).

The second statement is the empirical counterpart. At a large enough training set, two models trained on disjoint subsets of the data learn nearly the same score and generate nearly the same samples, and those samples are not copies of their training images ([[kadkhodaie2024generalization]]).

![[Denoisers trained on disjoint subsets learn the same model at a large sample size]]

This is a stronger demonstration of convergence than comparing average training and test performance, because it asks whether the learned function depends on the particular sample at all; the source itself calls its comparison of generated samples stronger evidence than the average-performance comparison ([[kadkhodaie2024generalization]], Section 2.2). The source calls the agreement of the two models a vanishing model variance ([[kadkhodaie2024generalization]]).

The third statement measures how the memorization of a trained model falls as the training set grows ([[gu2025memorization]]).

![[Memorization of a diffusion model falls as the training set grows]]

The fourth statement shows that the target can push a model back to memorization even when the training set is the full CIFAR-10 set. Training an unconditional EDM and a conditional EDM with unique class labels on the full CIFAR-10 set, the memorization ratio is zero for the first even when training is extended to 12,000 epochs and more than $65\%$ for the second within 12,000 epochs, although the label only identifies the image and does not describe its content ([[gu2025memorization]]).

![[Unique class labels trigger memorization of the full CIFAR-10 training set]]

## What a network knows before it copies

The statements above compare training sets of different sizes. A second question is what happens during one training run on a fixed set. Copying comes late. What comes first is simple, and it is shared by every large sample of the same images.

The first measurement asks which statistics of the images a network uses. It tests the network, while it trains, on images and on Gaussian samples that have the same mean and covariance ([[bardone2026theory]]).

![[A U-Net denoiser fits real images no better than Gaussian samples for its first thousand steps]]

As long as the two losses are equal, the network has gained nothing from the images beyond their mean and covariance. The best denoiser for Gaussian data is linear, and a longer experiment follows the generated images with respect to it: they [[A U-Net denoiser approaches the linear denoiser of its training faces and later drifts away|first approach the images of the linear denoiser and later drift away]], earlier and further when the training set is small ([[wang2026random]]).

The second measurement compares the images themselves with those of a denoiser that is computed from the training set and not trained. Each of its pixels sees only a patch of the noisy image ([[hunt2026exact]]).

![[Image diffusion models agree best with a patch-restricted Bayesian denoiser early in training]]

Two networks trained on disjoint sets of 10,000 images agree at this stage, so the agreement between networks is reached early and is not only a property of the end of training. The patch denoiser is not linear, and it is close to the network image by image.

How long the network can train before it copies depends on the size of the training set. This has been measured with the network and the learning rate fixed and only the number $n$ of training images changed ([[bonnaire2025why]]).

![[A U-Net denoiser starts copying its training faces after a number of steps proportional to the size of the training set]]

There are two time scales. The time at which the images become good does not depend on $n$, and the time at which copying starts grows in proportion to $n$. If $n$ is large enough there is an interval between them, and a network stopped inside it generates new images. Stopping training there is a case of [[early stopping]]. Above a still larger size of the training set, which grows with the number of parameters, no copies appear within two million steps. The source reads this as a limit of the capacity ([[bonnaire2025why]], Section 2). A concurrent paper finds [[Diffusion models of images and of text start copying after a number of steps roughly proportional to the size of the training set|nearly the same law for color images and for text]], in models of up to half a billion parameters ([[favero2025bigger]]).

The same paper shows what two networks share before they copy, with two disjoint sets of only 2,048 faces.

![[Two image denoisers trained on disjoint faces generate nearly the same images until they start copying]]

So the agreement of the second statement above does not need a large training set. A small one gives it too, for a limited time. Agreement early in training does not mean that the images are good: the network may know only part of the structure of the data. On synthetic strings with known rules, [[A diffusion model learns the rules of a random hierarchy before it copies only if it has enough training strings|a network with too few examples learns the rules of the lower levels and satisfies the others only by copying]] ([[favero2025bigger]]).

Why the two times differ has been calculated only for denoisers whose features are fixed. In each case the part of the score that all samples share is carried by large eigenvalues, which are learned fast, and the part that belongs to one sample by small ones, which are learned slowly. With random features, [[A random features denoiser learns the data distribution at a time of order one and overfits its sample at a time of order n over d|the test loss starts to rise at a time of order $n/d$]] ([[bonnaire2025why]]). In the lazy regime, with noises that are frozen before training, [[A lazily trained denoiser learns the covariance of the data before the noise of its training copies by a factor n over d|the modes that carry the noises are later than those of the covariance by the same factor]] ([[urfin2026first]]). For a kernel of the distance between two inputs, [[At low noise the kernel eigenvalues in a direction localized at one training point average to order one over the sample size|the directions localized at one training point have eigenvalues of order $1/n$ on average]] ([[favero2025bigger]]). In a U-Net of finite width, [[Damping the small eigenvalues of its tangent kernel keeps a U-Net denoiser from copying its training faces|damping the second group of modes]] keeps the network from copying for the whole run. The page [[Why diffusion models generalize]] says what these results leave open for networks that learn features.

## A boundary that can be computed

For one family of denoisers the transition from copying to agreement is known without training. The denoiser is the average over the training images, weighted by how well each explains what a pixel is allowed to see of the noisy image. If the pixel sees everything, this is the optimum of the objective, which copies. If it sees less, the answer depends on how much ([[hunt2026exact]]).

![[An information-restricted denoiser memorizes when its observation carries more information than the log of the sample size]]

The sample size needed to avoid copying is therefore exponential in the information of the observation, not in the number of pixels. Above the boundary [[Information-restricted denoisers built from two independent training sets converge to the same function|the denoisers of two independent training sets converge to the same function]]. The time in this statement is that of the diffusion: less noise means more information, so copying threatens at the end of the reverse process, and the source finds that the patch at the boundary shrinks as the noise falls (Section 5.1). There is no training time, and the function that the two training sets agree on is the best one for the restricted view, which need not be close to the true denoiser.

A linear denoiser never copies, since it depends on the training set only through the mean and the covariance. For it the dependence on the sample can be computed: on average [[A finite training set acts on the optimal linear denoiser like a larger noise level|a finite training set acts like a larger noise level]], and [[Optimal linear denoisers of two training sets differ most in directions whose variance matches the renormalized noise|two training sets differ most in the directions whose variance equals that level]] ([[wang2026random]]). In trained networks the theory predicts in part which images differ between two training sets, and it underestimates by how much. The networks of the same source [[Image diffusion models stop copying at a few thousand training images and then agree more across training sets|copy at a thousand images and stop at a few thousand]], a transition that the linear theory does not describe.

## Evidence and limits

The theory is a derivation, not a convergence theorem. [[gu2025memorization]] derives the minimizer of the denoising score matching objective in Appendix A.1, and says explicitly that the objective is non-convex in the parameters, that reaching the minimizer requires sufficient capacity, and that the optimisation may get stuck in a local optimum. The statement [[The optimal denoising score reproduces the training set]] should be read with that gap in mind: it describes the optimum, and a trained model can be far from it.

The empirical evidence comes from image models at the sizes the papers could train. [[kadkhodaie2024generalization]] train [[U-Net]] denoisers on CelebA and [[LSUN|LSUN]] bedroom images, at $80 \times 80$ and at training-set sizes from $1$ to $10^{5}$, and BF-CNN denoisers on CelebA HQ at $40 \times 40$ at sizes from $1$ to $10^{4}$ and on LSUN bedroom at $32 \times 32$ at $n = 20{,}000$, and report that the transition size depends on the architecture, the image size and the data distribution (Appendix B; B.3 for the BF-CNN; B.4 for the image size). They do not give a law for the transition. [[gu2025memorization]] train EDM models with the DDPM++ architecture on CIFAR-10 and on [[FFHQ]] downsampled to $64 \times 64$, compare DDPM++ with NCSN++ in the [[U-Net skip connection|skip-connection]] experiments on CIFAR-10, and fine-tune a Stable Diffusion checkpoint (the miniSD model of the SD 1.4 line) on Imagenette, and measure the memorization ratio with a nearest-neighbour criterion. They report that data dimension, model width, time embedding, skip connections, training time and conditioning all change the ratio, and that the trends agree under an alternative criterion (Appendix F). Neither of the two papers proves that a trained network converges to a particular function; [[kadkhodaie2024generalization]] bounds the error in the density by the integrated optimality gap of the denoiser across noise levels (its Eq. 5), and neither paper gives a condition on the memorization ratio under which a model has learned the true density.

These two papers answer different questions. [[gu2025memorization]] derives the optimum of the objective and measures how much of a trained model's output replicates its training set, and at which training-set sizes that stops; [[kadkhodaie2024generalization]] measures trained models directly and attributes their agreement to the inductive bias of the architecture. Neither paper derives the transition size from the architecture, the image size and the data distribution. [[hunt2026exact]] derives it for the closed-form denoiser above, from the information in its observation, and not for a trained network.

The measurements early in training are on small images and at a few training-set sizes: 10,000 images of at most 64 pixels in [[hunt2026exact]], grayscale images in [[bardone2026theory]] and [[urfin2026first]]. They show what a network's output resembles at a given time. They do not show which part of the training, the architecture or the optimizer, causes the order.

The law for the copying time is measured, not proved, for networks that learn features. It rests on faces and CIFAR-10 images of $32 \times 32$ pixels, on at most 16,384 training images where copies are counted, on one language model with at most 1,024 training sequences, and on the losses of one text-to-image model that was fine-tuned on at most 8,192 images ([[bonnaire2025why]]; [[favero2025bigger]]). In [[favero2025bigger]] the fitted time is the one at which the training and the validation loss separate, and the first copies are seen later. What counts is the number of steps and not how often an example is seen: with full-batch updates, where every step uses each example once, the copying time on faces still grows in proportion to $n$, and [[Adam]] gives the same dependence ([[bonnaire2025why]], Appendix A).

The law does not by itself explain why the memorization ratio of [[gu2025memorization]] falls with $n$. That source compares training sets after the same number of passes over the data, and at a fixed batch size a number of steps in proportion to $n$ is the same number of passes for every $n$. The law says when copying starts, and not how fast it then grows. In the CIFAR-10 runs of [[favero2025bigger]] too, the share of copies after the same number of passes is far smaller for a larger set (Figure 1).

The memorization ratio is a nearest-neighbour measure with an empirical threshold of $1/3$; it is not a likelihood. The source reports that the trends agree under an alternative criterion (Appendix F) ([[gu2025memorization]]).

## Relation to other ideas

Memorization in diffusion models is not the same as [[Memorization of a dataset (definition)|memorization of a dataset by a classifier]], which says that a model can fit an arbitrary labelling of its inputs: a network whose labels are randomized still fits its training set ([[Memorization of random labels]]). In the diffusion experiments the labels are conditions supplied at generation time; [[gu2025memorization]] reports that conditioning on random labels leaves the memorization ratio at a level similar to that of true labels, and that raising the number of those classes raises it further (Section 6); in the classifier experiment the labels are the target that the network fits.

The question bears on the [[Generalization puzzle]]: a model can fit its training set and still generalize. Read against that puzzle, the objective of a diffusion model has a known optimum that reproduces its training set ([[gu2025memorization]]), so fitting the training set is not by itself a sign of a failed model. The question of what keeps a trained model away from that optimum, and what it learns instead, is [[Why diffusion models generalize]]; [[kadkhodaie2024generalization]] measure what a trained model learns, without stating the question.

The objective is [[Score matching]], and the architecture is [[Diffusion models]]. The sampling side is the subject of [[Sampling guarantees for diffusion models]]: an accurate score implies an accurate sampler, but the results here are about which score is learned, not about how well a given score is sampled. The source raises the privacy question for models that memorize their training data, quoting Somepalli et al. (2023) (Section 1).

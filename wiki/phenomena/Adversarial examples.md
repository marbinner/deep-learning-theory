---
type: phenomenon
aliases: [Adversarial vulnerability, Adversarial examples]
summary: "Small, imperceptible changes to an input that flip a classifier's prediction, shared across models and training sets, explained by linearity and not resolved by any attack-resistant training."
home:
  - "[[Generalization]]"
  - "[[Phenomena]]"
prerequisites: []
frameworks: []
models: []
status: established
review: draft
---

> [!claim]
> Small changes to an input, imperceptible to a human observer, can flip the prediction of a trained network with high confidence, and the same perturbation often misclassifies networks trained from scratch with different hyperparameters or on different training sets.

**Adversarial examples** are inputs $x + \delta$ with a perturbation $\delta$ small enough that the image is still read as $x$, but chosen so that a trained classifier misclassifies $x + \delta$ with high confidence. [[szegedy2014intriguing]] reported them as a property of deep networks learned by backpropagation: on MNIST, a perturbation small enough to leave the image visually unchanged misclassified every one of the six classifiers they studied, and the perturbation built for one classifier fooled the others ([[Close adversarial examples exist for every model of every network studied]]). [[goodfellow2015explaining]] gave the interpretation that the perturbations align with the weight vectors of the models, which makes them cheap to compute and shared across models; [[kurakin2017adversarial]] showed that the same attacks carry into the physical world; [[madry2019towards]] proposed training against an iterative adversary as the defence. The phenomenon measures the gap between what a classifier predicts and what a human reads in the same image, and the defences the sources test narrow it without closing it.

## The phenomenon

[[szegedy2014intriguing]] define the minimum-distortion image $D(x, l)$ of [[Adversarial perturbation]] — the image closest to $x$ that the classifier labels the target $l$ — and compute it approximately with box-constrained L-BFGS. On MNIST they study six classifiers: three softmax classifiers at different weight decays, two sigmoid networks and an autoencoder with a softmax readout. Every classifier has an adversarial example of average distortion between $0.058$ and $0.14$ on the $[0,1]$ pixel scale, and on the examples distorted for one classifier none of the other five misclassifies it correctly, while randomly distorted examples are still classified correctly in about half of the cases.

![[Close adversarial examples exist for every model of every network studied]]

The perturbation built for one classifier is not specific to it. Fed to a network trained from scratch with a different weight decay, a different number of hidden units, or a different architecture family, it misclassifies between $6.6\%$ and $48.1\%$ of the inputs, against $2\%$–$10.1\%$ for Gaussian noise of matched standard deviation. Splitting the training set in half, the examples built for a network trained on one half are still misclassified by the networks trained on the other at $5.1\%$–$8.2\%$ at the original distortion and $22\%$–$98\%$ when it is amplified to a standard deviation of $0.1$ (Table 4), though less often than across models. The source reads this as evidence that adversarial examples are "somewhat universal" rather than an overfit to one model, and it suggests that back-feeding adversarial examples to training might improve generalization: its own preliminary experiment reached a test error below $1.2\%$ on MNIST for a 100-100-10 network trained with a pool of adversarial examples mixed into the training set, against $1.6\%$ for a network of the same size regularized by weight decay alone ([[Adversarial examples transfer across models and training sets]]).

![[Adversarial examples transfer across models and training sets]]

The perturbation is also cheap to compute. [[goodfellow2015explaining]] generate one with the [[Fast gradient sign method]]: a single backpropagation per example, in the direction of the sign of the gradient of the training cost. On MNIST at a radius of $0.25$ on the $[0,1]$ scale, the method drives a shallow softmax classifier to an error rate of $99.9\%$ and a maxout network to $89.4\%$, with an average confidence of $97.6\%$ on the wrong class; on a preprocessed CIFAR-10 test set a convolutional maxout network reaches $87.15\%$ error at a radius of $0.1$ ([[The fast gradient sign method fools classifiers at a small radius]]).

![[The fast gradient sign method fools classifiers at a small radius]]

## The smallest model that shows it

The explanation that [[goodfellow2015explaining]] give rests on a linear model that already has adversarial examples: neural networks are too linear to resist linear adversarial perturbation. For a [[Linear predictor]] $f(x) = w^\top x$ with a perturbation bounded in the infinity norm, the change of the output is maximized by the perturbation $\delta = \varepsilon \, \mathrm{sign}(w)$ and grows by $\varepsilon \lVert w \rVert_1$, which grows linearly in the input dimension while the radius does not. A linear model with well-separated classes therefore has adversarial examples in high dimension, and the source calls this accidental steganography: the model attends to a signal that aligns with its weights and is invisible to the observer. The fast gradient sign method is this perturbation, read off the trained network's own cost; on logistic regression it is not an approximation but the truly most damaging perturbation of the box. The derivation is in the source's symbols, written out here in the wiki's:

![[A linear model has adversarial examples in high dimension]]

## Explanations

The linear explanation reads adversarial examples as a property of high-dimensional dot products: they are a result of models being too linear, rather than too nonlinear. [[goodfellow2015explaining]] support this with transfer experiments — adversarial examples transfer between models because different models trained on the same task learn similar functions, and the perturbations align with their weights — and with the generative-model control: an MP-DBM reaches $0.88\%$ error on MNIST through its inference procedure and is still vulnerable, at $97.5\%$ error under fast gradient sign perturbations of radius $0.25$, so being generative does not confer resistance. A second observation argues against the picture that adversarial examples finely tile the input space: in the source's reading, the direction of the perturbation matters most, not the specific point, and adversarial perturbations generalize across clean examples.

The same paper's adversarial-training experiment cuts the error on fast gradient sign examples on MNIST from $89.4\%$ to $17.9\%$ and the clean test error to $0.782\%$, while noise of the same radius leaves the adversarial error above $86\%$: the regularization is specific to the adversarial direction, not to noise ([[Adversarial training reduces the error on adversarial examples on MNIST]]).

![[Adversarial training reduces the error on adversarial examples on MNIST]]

The transfer and the concentration of the inner problem are the two facts [[madry2019towards]] build on. Training an [[Adversarial training|minimax]] objective — the worst-case loss over a perturbation set — needs the inner maximization, which earlier work linearized; Madry et al. measure the landscape instead. Projected gradient descent from many random starts finds many local maxima, widely separated in the ball, whose losses are well concentrated, without extreme outliers, over $10^5$ restarts per example ([[Local maxima of the inner adversarial problem are concentrated]]).

![[Local maxima of the inner adversarial problem are concentrated]]

The source reads the concentration as evidence that [[Projected gradient descent adversary|projected gradient descent]] is a universal adversary among first-order methods, and conjectures that no first-order attack finds significantly better local maxima than projected gradient descent; as far as that goes, it writes, a network trained to be robust against projected gradient descent is robust against a wide range of attacks that encompasses all current approaches.

![[No first-order adversary beats projected gradient descent]]

Three later papers each say something about how the inner maximization behaves and how robustness is measured, and the notes that embed them say what each has to do with the conjecture. [[deng2020understanding]] prove that in a wide two-layer network at random initialization, with a squared-error loss and a small perturbation radius, projected gradient ascent on the inner maximization from a start uniform in the ball reaches a local maximum of the loss in a number of steps polynomial in the inverse step size ([[Projected gradient ascent reaches a local maximum of the inner adversarial problem in polynomially many iterations]]), and that below a threshold radius the sphere holds one local optimum with high probability ([[In the initial phase of adversarial training projected gradient ascent finds the only local maximum of the inner problem with high probability]]). The source states both results for projected gradient ascent only; the note reads the second as evidence for the conjecture in that regime — a reading the source does not state — because a single local maximum leaves no adversary a better one to find. And [[tramer2020adaptive]] show that an attack designed for each defense circumvents thirteen published defenses whose own evaluations had reported robustness; the one place in the paper where two losses give different results turns out to be an attack implementation that omits the sign of the gradient ([[An adaptive attack designed for a defense's weakest link beats every standard attack on thirteen defenses]]). [[athalye2018obfuscated]] write that the adversarial training of Madry et al. does not cause obfuscated gradients: their optimization-based attacks succeed against it with some probability, without invalidating the claims of its paper, and its evaluation performs all of the tests for the characteristic behaviors the paper lists.

![[In the initial phase of adversarial training projected gradient ascent finds the only local maximum of the inner problem with high probability]]

![[Projected gradient ascent reaches a local maximum of the inner adversarial problem in polynomially many iterations]]

![[An adaptive attack designed for a defense's weakest link beats every standard attack on thirteen defenses]]

A second factor the source studies is capacity: the value of the saddle-point problem depends on the architecture, and robust classification requires a stronger classifier than clean classification. [[madry2019towards]] find that increasing the width of a network trained on natural examples increases its robustness against one-step perturbations, and that training against the iterative adversary only succeeds at sufficient capacity: small networks converge to a fixed class rather than to an accurate classifier. On CIFAR10, the wide ResNet trained against projected gradient descent keeps $87.3\%$ accuracy on natural examples and $45.8\%$ under a white-box attack of 20 projected gradient descent steps at a radius of $8$; the source reports that training against the fast gradient sign method alone leaves the network with no robustness against the iterative attack at large radii, a failure it attributes to label leaking.

![[Training against projected gradient descent resists a range of attacks on MNIST and CIFAR10]]

## How robust is it?

The phenomenon reaches beyond the screen. [[kurakin2017adversarial]] print clean and adversarial images on paper, photograph them with a phone camera under uncontrolled indoor lighting, crop them automatically and feed them to a pretrained Inception v3 classifier on the ImageNet validation set: at a radius of $16$ on the $0$–$255$ scale, the classifier's top-1 accuracy on the photographed adversarial images falls to $36.4\%$ in the average case, against $79.8\%$ top-1 and $91.9\%$ top-5 accuracy on the clean photos. On artificial transformations of the same images, brightness and contrast destroy fewer than $5\%$ of the adversarial examples, and blur, noise and JPEG encoding destroy at most $80\%$–$90\%$ of the iterative ones; none of the transformations destroys all of them ([[Adversarial images survive being printed and photographed]]).

![[Adversarial images survive being printed and photographed]]

The source also shows that the attacks do not depend on the network being known: printed adversarial images shown to a different, open-source classifier — the TensorFlow camera demo on a phone — still changed its classification, the authors demonstrating several printed clean and adversarial images; the source reports no success rate for this black-box check.

The defence is [[Adversarial training]] against the iterative adversary. On MNIST the adversarially trained convolutional network keeps $93.2\%$ accuracy under white-box projected gradient descent at the radius $0.3$, against $6.4\%$ for the standard-trained network under fast gradient sign, and $95.7\%$ under the same attack from an independently trained copy; on CIFAR10 the wide ResNet keeps $45.8\%$ under the white-box iterative attack ([[Training against projected gradient descent resists a range of attacks on MNIST and CIFAR10]]). The robustness is against the attacks in the papers' tables — $\ell_\infty$-bounded or transfer-based — and [[madry2019towards]] name more comprehensive notions of perceptual similarity as a direction for future research, while [[kurakin2017adversarial]] name attacks against other kinds of machine learning systems and attacks that model the physical transformation as future work.

## What is not understood

- **Why the gap exists.** [[szegedy2014intriguing]] ask why a network that generalizes well can be confused by examples indistinguishable from the test cases, and answer only that the adversarial negatives may be of extremely low probability and yet dense, "much like the rational numbers"; they write that there is no deep understanding of how often they appear.
- **Whether the linear story is complete.** [[goodfellow2015explaining]] read the transfer across models and the failure of generative models as evidence for linearity, but their own measure of the inner landscape shows perturbations with negative inner product with the gradient and correlation with the gradient direction that deteriorates as the perturbation grows — evidence that the subspace view does not capture all attacks ([[madry2019towards]]).
- **Whether the defence is enough.** The concentration of local maxima is measured on MNIST and CIFAR10, and the conjecture that projected gradient descent is universal among first-order adversaries is open; the training that realizes it trades clean accuracy for adversarial accuracy, and the sources report no guarantee beyond the perturbation set they train against.
- **What the perturbation set should be.** The sources restrict the adversary to an $\ell_\infty$ ball, and [[madry2019towards]] name more comprehensive notions of perceptual similarity as future research; the physical experiments show the attacks survive printing and photography, but no source states what the right adversary for a real deployment is.

---
type: phenomenon
summary: "Bayesian neural networks and Gaussian process classifiers often predict better when the posterior is sharpened by a temperature below one, a regularity with several competing partial explanations."
home: "[[Phenomena]]"
prerequisites:
  - "[[Bayesian inference]]"
  - "[[Posterior density of the parameters]]"
  - "[[Bayes predictive distribution]]"
frameworks:
  - "[[Bayesian deep learning]]"
models:
  - "[[Linear regression]]"
status: contested
review: draft
---

> [!claim]
> A posterior sharpened by a temperature below one often predicts better than the Bayesian posterior at temperature one, although the effect is absent in several settings and no single cause accounts for all instances.

The **cold posterior effect** is the observation that predictions from a Bayesian posterior which has been sharpened by a temperature below one can beat predictions from the untempered Bayesian posterior. [[wenzel2020how]] reported the effect prominently for ResNet-20 on CIFAR-10 and for a CNN-LSTM on IMDb, using stochastic gradient Markov chain Monte Carlo. Because Bayesian inference is optimal when the model is well specified, the effect is a diagnostic: either the prior or the likelihood is misspecified, or the posterior is not accurately simulated. Subsequent work has found the effect in Gaussian process classifiers and in several neural settings, and has also found settings in which it is absent. The page collects the empirical regularities and the proposed explanations; the status is **contested** because the sources disagree about whether data augmentation, dataset curation, the prior, or inference is the primary cause, and because at least one source finds the effect to be largely an artifact of data augmentation while others find it without augmentation.

## The phenomenon

[[wenzel2020how]] introduced the cold posterior effect as a systematic failure of the untempered posterior in deep networks. On CIFAR-10 with a ResNet-20 and random crops and horizontal flips, lowering the temperature improved both test accuracy and test cross-entropy all the way to very small temperatures; on IMDb with a CNN-LSTM the best temperature was also well below one.

![[Cold posteriors improve predictive performance on CIFAR-10 and IMDb]]

In the ResNet-20 CIFAR-10 experiments, the effect did not disappear when the prior variance was varied. The source varied the variance of the isotropic Gaussian prior over the parameters of the ResNet-20 and found that every prior variance tried retained a cold posterior, while the standard normal prior produced prior draws whose class predictions were concentrated on the same few classes for all inputs.

![[The cold posterior effect persists across Gaussian prior variances]]

![[A standard normal prior concentrates the class predictions of a ResNet-20]]

The effect is not confined to finite Bayesian neural networks. [[adlam2020cold]] observed it in a neural network Gaussian process classifier on CIFAR-10: temperatures below one improved test log-likelihood and top-1 accuracy over the Bayesian posterior.

![[The cold posterior effect appears in a neural network Gaussian process classifier on CIFAR-10]]

Other sources reported settings without the effect. [[izmailov2021what]] used full-batch Hamiltonian Monte Carlo on a CNN-LSTM on IMDb without data augmentation and found temperature one optimal for accuracy and log-likelihood. [[noci2021disentangling]] used stochastic gradient Markov chain Monte Carlo on the full SVHN and CIFAR-10 datasets without augmentation and found temperature one close to optimal.

![[Full-batch Hamiltonian Monte Carlo at temperature one is optimal on IMDb without data augmentation]]

![[SG-MCMC without data augmentation shows no cold posterior effect on SVHN and CIFAR-10]]

## The smallest model that shows it

The effect does not require a neural network or an approximate sampler. [[zhang2024if]] exhibit it in exact Bayesian linear regression with more parameters than training samples: both the likelihood and the prior are Gaussian, so the tempered posterior predictive is available in closed form, and yet a misspecified prior or a misspecified likelihood can make the Bayesian posterior underfit and make a colder posterior better.

![[Exact Bayesian linear regression with a misspecified prior or likelihood can show a cold posterior effect]]

This example shows that the effect cannot be attributed to stochastic gradient Langevin dynamics or to any other approximate inference method alone: it can appear with exact inference when the model is misspecified. The source uses this and a general argument to characterize the effect in terms of underfitting.

![[A cold posterior effect implies that the Bayesian posterior underfits]]

## Explanations

### Data augmentation and the likelihood

[[noci2021disentangling]] describes the data augmentation hypothesis as the claim that the cold posterior effect is largely an artifact of data augmentation and that turning off data augmentation is sufficient to remove it, and notes that the hypothesis gained traction after [[izmailov2021what]] and Fortuin et al. pointed out that turning off augmentation removes the effect in the ResNet-20 CIFAR-10 setting of [[wenzel2020how]]. [[izmailov2021what]] ran the ResNet-20 CIFAR-10 code of [[wenzel2020how]] with and without data augmentation for both batch normalization and filter response normalization, and found the effect present with augmentation and absent without it. [[noci2021disentangling]] confirmed the contrast on SVHN and CIFAR-10 in its stochastic gradient MCMC experiments.

![[Standard data augmentation produces a cold posterior effect in Wenzel's ResNet-20 CIFAR-10 experiments]]

![[Turning off data augmentation removes the cold posterior effect in Wenzel's ResNet-20 CIFAR-10 experiments]]

![[Data augmentation produces a cold posterior effect on SVHN and CIFAR-10]]

The conclusion that the effect is merely an artifact of augmentation was challenged. [[izmailov2021what]] notes that the expected randomly perturbed log-likelihood does not have a clean interpretation as a valid likelihood function, and [[noci2021disentangling]] describes data augmentation as a technique that technically does not obey the likelihood principle. [[nabarro2022data]] constructed likelihoods that average the network's predicted probabilities or logits over the augmentation distribution and gave multi-sample lower bounds for the resulting log-likelihoods. With a ResNet-20 on CIFAR-10 and gradient-guided Monte Carlo, those principled likelihoods still showed a cold posterior effect, with the exception of averaging logits over a finite orbit, which was a poor-performing model.

![[Principled data-augmentation likelihoods retain the cold posterior effect on CIFAR-10]]

[[noci2021disentangling]] also showed that augmentation is not necessary for the effect, because other interventions on the same datasets produce it without augmentation. [[zhang2024if]] argues that data augmentation creates the effect only when it conveys information and induces underfitting: on MNIST with a small convolutional network, standard random crop and horizontal flip augmentation produced the effect while a fabricated augmentation that randomly permuted pixels did not.

![[Standard data augmentation produces a cold posterior effect on MNIST]]

![[Pixel-permutation data augmentation does not produce a cold posterior effect on MNIST]]

### Dataset curation and the target

[[aitchison2021statistical]] proposed that standard benchmarks are curated: ambiguous images with disagreeing labellers are excluded. Under a simple generative model in which an image is kept only when several independent labellers agree, the likelihood of a kept image is the single-labeller likelihood raised to the number of labellers, which acts like likelihood tempering with a constant equal to the inverse of that number.

![[Unanimous consensus curation makes the likelihood as strong as a tempered likelihood]]

The source presents two empirical tests of this account. On Galaxy Zoo 2, the cold posterior effect was much stronger on a subset selected for strong labeller agreement than on a random uncurated subset. On CIFAR-10H, where each image carries about fifty human labels, the tempering effect was far smaller than when training on a single label per image.

![[Curated Galaxy Zoo 2 labels show a stronger cold posterior effect than uncurated labels]]

![[Many human labels largely remove the tempering effect on CIFAR-10H]]

[[noci2021disentangling]] implemented a synthetic curation procedure in which trained networks supply the labels and found the effect only when both the training and test sets were curated, not when only the training set was curated.

![[Synthetic curation produces a cold posterior effect when both training and test sets are curated]]

[[aitchison2021statistical]] notes that the correspondence to exact tempering requires marginalizing over rejected images and using the same curation process at test time, so the optimal temperature need not equal the inverse of the number of labellers. The source also reports that adding label noise destroys and eventually reverses the effect (Fig. 7), which it reads as evidence that cold posteriors exploit specific properties of curated labels, such as their near certainty of representing the true class, that are destroyed by adding noise.

### The prior and underfitting

The prior itself can make the tempered posterior better. [[noci2021disentangling]] varied only the training sample size on SVHN without data augmentation: random subsampling created a cold posterior effect that was stronger for smaller samples, when the relative influence of the prior on the posterior is larger.

![[Random subsampling produces a cold posterior effect on SVHN that is stronger for smaller samples]]

[[zhang2024if]] ties this to underfitting. In its small convolutional network on MNIST, a narrow isotropic Gaussian prior caused severe underfitting and a strong cold posterior effect; a flatter prior reduced both, and a larger convolutional network with less underfitting showed a strongly alleviated effect.

![[A narrow Gaussian prior produces a strong cold posterior effect on MNIST]]

![[A larger CNN strongly alleviates the cold posterior effect on MNIST]]

### Overestimated aleatoric uncertainty

[[adlam2020cold]] proposes a prior-side account for classification datasets whose labels are reliable. Standard priors over functions can assign too much aleatoric uncertainty, meaning that they put non-negligible probability on different labels for the same input. In a Gaussian process classifier, lowering the temperature reduces the probability that two labels drawn at the same input differ. In Gaussian process regression, where inference is exact, tempering scales the predictive variance by the temperature and is equivalent to rescaling both the kernel and the observation noise; it can therefore improve the likelihood when the observation-noise scale is overestimated, while correct estimation makes temperature one optimal.

### Inference and the sampler

[[wenzel2020how]] checked whether approximate stochastic gradient MCMC could itself explain the effect. On synthetic classification data generated by a small multilayer perceptron drawn from its prior, stochastic gradient MCMC agreed closely with full-batch Hamiltonian Monte Carlo and both were optimal at temperature one, so the lack of an accept-reject step does not explain the effect. Changing the minibatch size in the main experiments also left a temperature below one optimal.

![[A prior-drawn multilayer perceptron shows no cold posterior effect under SG-MCMC or Hamiltonian Monte Carlo]]

![[Cold posteriors remain optimal across minibatch sizes in the ResNet-20 and CNN-LSTM experiments]]

[[izmailov2021what]] reported a setting in which tempering helps for a different reason: under additive Gaussian input noise on MNIST, a low-temperature Hamiltonian Monte Carlo posterior matched the robustness of stochastic gradient descent while the temperature-one posterior degraded faster. The same source notes that while posterior tempering does not seem necessary for good predictive performance with Bayesian neural networks, it may be helpful under distribution shift, and reports in Appendix F that decreasing the temperature can improve robustness to noise in the test inputs.

![[Cold posteriors improve robustness on MNIST under additive Gaussian noise]]

## How robust is it?

Across the sources, the effect is reported with a ResNet-20 and random crops and flips on CIFAR-10 and with a CNN-LSTM on IMDb ([[wenzel2020how]]), with a neural network Gaussian process classifier on CIFAR-10 ([[adlam2020cold]]), with a small convolutional network on MNIST under a narrow prior ([[zhang2024if]]), with curated Galaxy Zoo 2 labels ([[aitchison2021statistical]]), and with synthetic curation or subsampling ([[noci2021disentangling]]) or principled augmentation likelihoods ([[nabarro2022data]]). It is reported absent or much weaker without data augmentation in the ResNet-20 CIFAR-10 experiments ([[izmailov2021what]]), in the SVHN and CIFAR-10 SG-MCMC experiments ([[noci2021disentangling]]), with full-batch Hamiltonian Monte Carlo on IMDb without augmentation ([[izmailov2021what]]), on uncurated subsets compared with curated ones and with around fifty labels per image on CIFAR-10H ([[aitchison2021statistical]]), and under pixel-permutation augmentation on MNIST ([[zhang2024if]]).

[[wenzel2020how]] found the effect for every Gaussian prior variance it tried in the ResNet-20 CIFAR-10 experiments and found it stronger with multilayer perceptron capacity; [[zhang2024if]] found it stronger for a smaller CNN and weaker for a larger one; [[noci2021disentangling]] found it stronger for smaller random subsamples of SVHN; and [[nabarro2022data]] found it across several principled augmentation likelihoods but not when averaging logits over a finite orbit. [[izmailov2021what]] also found that on CIFAR-10 and IMDb the posterior predictive at temperature one is robust across a wide range of Gaussian prior variances, and that on IMDb a heavier-tailed logistic prior provides slightly better performance than Gaussian and mixture-of-Gaussians priors.

## What is not understood

No source identifies one cause that accounts for all instances. [[noci2021disentangling]] concludes that cold posteriors observed in practice are unlikely to have a single simple cause and that no simple fix should be expected; [[zhang2024if]] attributes the effect to underfitting from misspecified likelihoods or priors and recommends more powerful likelihoods and better specified priors; and [[aitchison2021statistical]] allows that curation, model misspecification and sampler noise may all contribute in different proportions.

How to include data augmentation in a Bayesian model remains open. [[izmailov2021what]] notes that random augmentations make the posterior log-density stochastic and that the expected randomly perturbed log-likelihood has no clean interpretation as a valid likelihood function, and [[noci2021disentangling]] likewise describes standard data augmentation as not obeying the likelihood principle, while [[nabarro2022data]] shows that principled likelihoods that average over augmentations still exhibit the effect. The sources also disagree about how to read the absence of the effect without augmentation: [[izmailov2021what]] calls data augmentation the key factor in the original experiments, whereas [[nabarro2022data]] suggests that the absence may reflect a misspecified model that omits augmentation, and [[zhang2024if]] treats meaningful augmentation as a source of underfitting.

[[aitchison2021statistical]] states that the match between curation and temperature is not exact when rejected points are unknown or the test set is uncurated, and [[noci2021disentangling]] attributes the stronger effect at smaller sample sizes to the prior while noting that prior issues could also underlie the augmentation effect. [[izmailov2021what]] notes that posterior tempering does not seem necessary for good predictive performance with Bayesian neural networks but may be helpful under distribution shift, and reports in Appendix F that decreasing the temperature can improve robustness to noise in the test inputs. Finally, [[zhang2024if]] defines the cold posterior effect by a negative derivative of the Bayes loss at inverse temperature one (Definition 1), while empirical sources such as [[wenzel2020how]] report test accuracy and cross-entropy across a range of temperatures.

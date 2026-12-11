---
type: phenomenon
aliases: [HTSR, Heavy-Tailed Self-Regularization, HT-SR]
summary: "The spectra of trained weight matrices develop power-law tails whose exponent tracks the quality of the model."
home: "[[Phenomena]]"
prerequisites: ["[[Marchenko-Pastur law]]", "[[Heavy-tailed distribution]]"]
frameworks: ["[[Random matrix theory]]"]
models: []
status: partial
review: draft
---

> [!claim]
> The empirical spectral densities of the weight matrices of well-trained deep networks have heavy tails that follow a power law, and across pretrained models a smaller fitted exponent ranks with a higher test accuracy.

**Heavy-tailed self-regularization** is the name [[martin2018implicit]] gave to what they found when they applied random matrix theory to the weight matrices of production-quality trained networks: the empirical spectral density of a layer's correlation matrix is not the Marchenko–Pastur density of a random matrix but one with a heavy tail, and the tail follows a power law whose exponent, fitted over twenty-four ImageNet layers and eighty-two NLP layers, lies between 2 and 4 for more than $80\%$ of them. The name says two things at once. *Self-regularization* is the claim that the training process itself regularizes the network — the spectrum shrinks and develops structure without any penalty added to the loss — and *heavy-tailed* is the claim that the regularization it produces is of the kind random matrix theory predicts for matrices whose entries are drawn from heavy-tailed distributions, not of the Tikhonov kind that a few spikes out of a random bulk would suggest. The phenomenon matters because it ties a quantity readable from the weights alone, without data or labels, to the quality of the model: the same program that found the spectra later used the exponent to predict the test accuracies of pretrained models and to train towards a balanced one.

## The phenomenon

The observation has three parts, each a result of its own. The spectra themselves:

![[The weight matrices of trained networks have heavy-tailed eigenvalue spectra]]

The exponent as a predictor of quality, across pretrained models of one architecture series:

![[A smaller power-law exponent of the weight spectra tracks a higher test accuracy]]

And the one experiment in which a single knob moves the spectrum through the phases and the accuracy with it:

![[A trained network with a smaller batch size has a more heavy-tailed spectrum and a higher test accuracy]]

What the three have in common is the object the spectra are read from. For a layer with weight matrix $\mathbf{W}$, the source forms the normalized correlation matrix $\mathbf{X} = \frac{1}{N}\,\mathbf{W}^{\top}\mathbf{W}$, histograms its eigenvalues on a log-log scale, and fits the tail with a power law, the exponent being the [[Power-law exponent of a weight spectrum|power-law exponent]] $\alpha$. The fit is the Clauset–Shalizi–Newman maximum-likelihood estimator, reliable for exponents between about $1.5$ and $3.5$; exponents fitted beyond that range, as for some layers of InceptionV3, are not trustworthy by the source's own account. The exponent is a shape, not a scale: a matrix whose ordered eigenvalues decay as $\lambda_k = \lambda_1 k^{-s}$ has $\alpha = 1 + 1/s$ — a relation [[zhou2023temperature]] derive in its Appendix A.2, not one the source of the phenomenon states — so a small $\alpha$ says the spectrum carries eigenvalues across many scales rather than concentrated at a few.

The source reads the heavy tail as a signature of implicit regularization, and orders the possible shapes of the spectrum into phases of training. The five phases plus one, in the order of increasing implicit self-regularization, are Random-like (the spectrum fits the Marchenko–Pastur law), Bleeding-out (a few eigenvalues push at the bulk edge), Bulk+Spikes (a random bulk with well-separated spikes, the Tikhonov-like case), Bulk-decay (the edge above $\lambda^{+}$ is not concave and heavy-tailed eigenvalue mass sits above $\lambda^{+}$), Heavy-Tailed (no bulk edge fits at all; the whole tail is a power law), and Rank-collapse (the degenerate case of over-regularization, with a spike of mass at zero). The MP Soft Rank, the ratio of the fitted bulk edge to the largest eigenvalue, falls along this order and reaches zero in the Heavy-Tailed phase. The phases are a visual taxonomy rather than a theorem: each is recognized by the shape of the spectrum, and the order is the source's, justified by the ranks and by the one experiment below.

## The smallest model that shows it

The source exhibits all five main phases on one small network by changing one knob. MiniAlexNet — two convolutional layers with batch normalization and max pooling, then two fully connected layers with ReLU, then a final fully connected layer of ten nodes with softmax — is trained on [[CIFAR-10]] with [[Stochastic gradient descent with momentum|stochastic gradient descent with momentum]], with no explicit regularization at all (the baseline of Section 6 employs none), at batch sizes from $500$ down to $2$. As the batch size falls, the spectral density of FC1 moves through all five main phases and that of FC2 through four of them, from Random-like, through Bleeding-out and Bulk+Spikes, to a shape consistent with Heavy-Tailed at $b = 2$, while the Stable Rank and the MP Soft Rank fall systematically as the batch size falls and the test accuracy rises over the range the experiment spans. The source reads this as the generalization gap seen in the spectrum: smaller batches make the training process itself more strongly self-regularizing, and it is that regularization that improves the test accuracy.

![[A trained network with a smaller batch size has a more heavy-tailed spectrum and a higher test accuracy]]

This is the one place where the phase picture is exhibited by changing a single knob, and it is one small network on one dataset. The batch sizes it varies, from $2$ to $500$, stop well below the $10^3$ to $10^4$ where the generalization gap is usually studied, and the same knob changes the gradient noise, the number of steps and the effective learning rate at once.

## Explanations

The explanation the source offers is a model of the weight matrix as noise plus signal. A layer's matrix is written $\mathbf{W} \simeq \mathbf{W}^{\mathrm{rand}} + \Delta$, where $\mathbf{W}^{\mathrm{rand}}$ is the part a random matrix would have and $\Delta$ the correlation the training process writes into it. When the signal is small or weakly correlated, the sum is well approximated by a Marchenko–Pastur matrix, perhaps after removing a few spikes: this is the Bulk+Spikes phase, and its regularization is Tikhonov-like, with a size scale that separates signal from noise. When the signal is large and strongly correlated, the noise part becomes negligible and the matrix is better modelled by random-matrix theory for heavy-tailed entries: this is the Heavy-Tailed phase, where no size scale separates the two parts and the regularization is, in the source's word, non-traditional. The three heavy-tailed universality classes — weakly, moderately and very heavy-tailed, set by the tail exponent of the entries — are each modelled with a power-law tail of the spectral density at finite size, and nearly all of the ESDs of the twenty-four ImageNet layers and the eighty-two AllenNLP layers appear to fall into the $2<\mu<4$ class (Section 4.4).

> [!notation]
> - $\mathbf{W}^{\mathrm{rand}}$ — the part of the weight matrix that a random matrix of the same aspect ratio would have: the "noise".
> - $\Delta$ — the part of the weight matrix that the training process writes into it beyond the noise: the "signal".

The model is a reading of the spectra, not a derivation: the source's own account of the batch-size effect is that small batches let the training process "squeeze out" finer-scale correlations from the data that large batches average away, and it offers no derivation of that. What the program does have, beyond the correlations, is one causal use of the exponent:

![[A layer-wise learning-rate schedule that balances the spectral exponent improves test accuracy]]

[[zhou2023temperature]] read a large per-layer exponent as an undertrained layer and a small one as an overtrained layer, and assigned each layer a learning rate linear in its exponent, so that training drives the layers towards a common one. The schedule beats tuned SGD baselines on test accuracy on CIFAR-10 and CIFAR-100, among other datasets. The paper does not compare its schedule with the noise-plus-signal model.

A second explanation of the same spectra lives elsewhere in this wiki. [[Heavy-tailed gradient noise]] is the observation that the stochastic gradient noise of trained networks has a tail index far below two, so that SGD behaves like a process driven by heavy-tailed Lévy noise rather than Brownian motion ([[simsekli2019tail]], [[gurbuzbalaban2021heavy]]). The two heavy tails are different objects — one is the spectrum of one matrix at the end of training, the other the distribution of the noise during training — and the sources do not claim they are the same phenomenon. [[zhou2023temperature]] cites the heavy-tailed-noise results as "further adding support to HT-SR Theory", but no source connects the two measurements: the batch-size experiment of the phenomenon page varies the noise level and moves the spectrum and the accuracy together (the source's own account is that small batches "squeeze out" finer-scale correlations from the data), while [[simsekli2019tail]] reports that increasing the size of the minibatch "has a very little impact on the tail-index". What would tell the two explanations apart is a measurement of the gradient noise during the same runs whose spectra are fitted, which neither source reports.

## How robust is it?

The spectral observation is robust across architectures and domains: power-law or truncated-power-law fits with $p$-values at most $0.05$ hold for the twenty-four ImageNet layers and the eighty-two NLP layers of the source, across the convolutional architectures of the vision models and the fully connected layers of the AllenNLP text models, with more than $80\%$ of the exponents in $[2, 4]$. The exceptions: the layers of InceptionV3 fit an anomalously large exponent because of a dip in its spectral density, and the source singles them out as unusual rather than folding them in.

Across the corpus of 108 regressions the power-law-based metrics are somewhat better on $R^2$ and much better on RMSE, and the fits range from good to uncorrelated across model series; the rank correlation between the power-law-based metrics and the reported test accuracy is best on the larger, more complex ResNet series (the source names the ResNet series, not ResNet-1K), and the source's own supplementary figures show fits "ranging from remarkably good to completely uncorrelated" across model–dataset pairs; poorly-trained models behave anomalously on the norm-based metrics, while the power-law-based metrics display more consistent behavior even on less well-trained models. The batch-size experiment averages an ensemble of ten runs per batch size, and it is one network on one dataset.

The estimator bounds the range of exponents the program can read: the Clauset–Shalizi–Newman fit works reasonably well only between about $1.5$ and $3.5$, and in the range $2<\mu<4$ the fitted exponent has substantial deviations due to finite-size effects.

## What is not understood

Why the exponent should track quality at all is the open question. The source states the connection as an observed correlation and its follow-up as a prediction of trends, not as a mechanism: no derivation connects the tail of a weight spectrum to the generalization error, and no controlled experiment separates the exponent from the training recipe that produced it. The speculation that all well-optimized large networks display heavy-tailed self-regularization is exactly that — a speculation, offered in the source.

What is missing is a theory of what the training process writes into the weights and why. The noise-plus-signal model is a reading of the spectra, not a derivation: the source's account of the batch-size effect is that small batches let the training process "squeeze out" finer-scale correlations (Section 7), and it offers no derivation of that; the order of the phases is part of the theory as the source states it, but what fixes the order is not derived. The gradient-noise explanation and the spectral explanation of the same regularizing effect are cited by [[zhou2023temperature]] as adding support to HT-SR Theory, but neither source measures the two on the same runs. And the practical program — predicting quality from the weights, training towards a balanced exponent — has been tried on the benchmarks its sources tried it on, and in [[zhou2023temperature]]'s Appendix G on object detection and language modelling as well.

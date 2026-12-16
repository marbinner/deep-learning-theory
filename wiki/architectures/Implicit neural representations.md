---
type: architecture
aliases: [INR, SIREN, Sinusoidal representation network]
summary: "A network as a function of coordinates that stores one signal, and the role of periodic activations and of input encodings."
home: "[[Architectures]]"
prerequisites: ["[[Multilayer perceptron]]"]
explains: ["[[Spectral bias]]"]
review: draft
---

> [!claim]
> An implicit neural representation stores one signal — an image, a shape, a wavefield — in the parameters of a network that maps coordinates to signal values, so the resolution is the network's capacity and not a grid's; on low-dimensional coordinate inputs a standard multilayer perceptron fits the low frequencies of the signal and not the high ones ([[Fourier features overcome spectral bias in coordinate MLPs]]), and the two fixes that the sources propose, a periodic activation ([[sitzmann2020implicit]]) and a Fourier feature mapping of the inputs ([[tancik2020fourier]]), are each reported to let the network fit the fine detail.

**Implicit neural representations** are networks used as representations of signals rather than as classifiers: the input is a coordinate — a pixel position, a point in space, a time — and the output is the value of one signal there, so that one trained network *is* the signal, in compressed form and at any resolution the reader asks for. The term names the use, not one architecture: the networks are [[Multilayer perceptron|multilayer perceptrons]], and what is specific to the use is the setting — one fixed signal, sampled at coordinates, fitted by gradient descent ([[A single fixed signal is the target]]) — and the two design choices the sources make for it: the [[Sine activation]] of the [[sitzmann2020implicit|SIREN]] of Sitzmann et al., and the Fourier feature mapping of Tancik et al. What the wiki holds about this setting is an empirical finding for each fix and a kernel proposition for the mapping; there is no approximation theorem here that is specific to the architecture.

## Definition

A signal is a function of coordinates, and an implicit neural representation is a network that parameterizes it. In the source's formulation ([[sitzmann2020implicit]], Section 3), one seeks a function $\Phi$ that satisfies a set of constraints relating the function and its derivatives to given quantities,

$$F\bigl(x, \Phi, \nabla_x \Phi, \nabla_x^2 \Phi, \ldots\bigr) = 0,$$

and casts the search as a feasibility problem: find $\Phi$ so that each constraint $\mathcal{C}_m$ vanishes on its domain $\mathcal{K}_m$,

$$\text{find } \Phi(x) \quad \text{subject to } \mathcal{C}_m\bigl(a(x), \Phi(x), \nabla\Phi(x), \ldots\bigr) = 0 \quad \forall x \in \mathcal{K}_m,\ m = 1, \ldots, M.$$

The constraints are turned into a loss by integrating the norm of each residual over its domain, and in practice the integral is estimated by sampling: the dataset is a set of coordinates with the values of the quantities that the constraints mention at them, sampled dynamically at training time. The function is parameterized as a fully connected network, $f(x;\theta)$, and trained by gradient descent on that loss. Three cases of the constraint recur:

- **Curve fitting.** The constraint is $\Phi(x_i) = y_i$ at the sampled coordinates, and the loss is the squared error on the values. This is the case of [[A single fixed signal is the target]]: the labels are the values of one signal at the coordinates, with no noise.
- **Derivative supervision.** The constraint mentions a derivative of $\Phi$ — its gradient or its Laplacian — and the network is never shown the function values ([[A SIREN fits a signal and its derivatives from supervision on the derivatives alone]]).
- **A constraint on $\Phi$ itself.** The Eikonal equation of the signed distance function experiment constrains the norm of the gradient of $\Phi$ to be $1$ almost everywhere, which is a property of the function rather than a fit to data ([[sitzmann2020implicit]], Section 4.2).

Two architectures carry the name in the literature. The **SIREN** ([[sitzmann2020implicit]]) is the fully connected network in which every layer applies the [[Sine activation]] after its affine map; its weights act as angular frequencies and its biases as phase offsets, and the paper's initialization draws each hidden weight uniformly from an interval of half-width $\sqrt{6/n}$ for an $n$-input layer, with a first-layer frequency of $30$, so that the input to every sine is standard normal at initialization and the frequency grows slowly through the layers. The **Fourier feature mapping** ([[tancik2020fourier]]) leaves the network a standard one and maps each input coordinate $x$ through a fixed set of sinusoids before the first layer,

$$\gamma(x) = \bigl[a_1 \cos(2\pi b_1^\top x),\, a_1 \sin(2\pi b_1^\top x),\, \ldots,\, a_m \cos(2\pi b_m^\top x),\, a_m \sin(2\pi b_m^\top x)\bigr]^\top,$$

with chosen frequency vectors $\mathbf{b}_j$ and amplitudes $a_j$; the source's experiments draw the $\mathbf{b}_j$ from an isotropic distribution and tune its scale. A standard multilayer perceptron on raw coordinates fits the low frequencies of a signal and essentially never the high ones ([[tancik2020fourier]], Section 3), and lacks the capacity to represent fine details and their derivatives ([[sitzmann2020implicit]], Section 1); both modifications address that failure, each in its own terms.

> [!notation]
> - $\mathcal{K}_m$ — the domain of the $m$-th constraint: the set of coordinates on which that constraint and its integral are taken.
> - $F$ — the system that the signal and its derivatives must satisfy, as a function of a coordinate, the value of the signal there and its derivatives.
> - $\mathcal{C}_m$ — the $m$-th constraint of the feasibility problem, the residual that must vanish.
> - $M$ — the number of constraints in the system.
> - $\mathbf{v}$ — an input coordinate, as [[A Fourier feature mapping makes the composed neural tangent kernel stationary]] writes it; the network's own input is $x$.
> - $a_j$, $\mathbf{b}_j$ — the amplitude and the frequency vector of the $j$-th sinusoid of the mapping, as [[A Fourier feature mapping makes the composed neural tangent kernel stationary]] writes them.

## What its structure assumes

**One signal, densely sampled.** The setting the sources state is [[A single fixed signal is the target]]: the data are samples of one fixed signal at coordinates drawn over its domain, and there is no second signal to generalize to. The kernel analysis of [[tancik2020fourier]] adds the condition on the inputs that its setting needs, [[Dense low-dimensional coordinate inputs]]: the coordinates are dense in a low-dimensional subset of $\mathbb{R}^d$, distributed with uniform density (pixel coordinates in the analysis; the 3D shape task of Section 6.2 samples points uniformly in the bounding box of the shape). The analysis is of that setting and not of the sparse, high-dimensional inputs that classification tasks present.

**A signal whose derivatives matter.** The signals the sources fit — natural images, shapes, wavefields — are the signals whose derivatives matter: the SIREN paper's motivation is that the derivatives of a signal are essential to many physical signals defined implicitly as the solution to partial differential equations, and its activation is chosen so that every derivative of a SIREN is itself a SIREN ([[sitzmann2020implicit]], Section 3.1). The sources state no smoothness class for the target and no approximation rate; what is assumed of the target is what the experiments fit.

**What the architecture does not assume.** The sources state nothing about locality, symmetry or translation; the representation is a plain fully connected network, and this wiki reads that as: every symmetry of the signal — periodicity, equivariance — has to be learned from the data or built in through the input mapping. The [[Sine activation]] is periodic, and the derivative of the sine is a phase-shifted sine, so every derivative of a SIREN is a SIREN again ([[Sine activation]], Section 3.1); the paper states no condition on the signals it fits beyond the experiments.

## Theory specific to it

The theory the wiki holds for this setting is one proposition and two empirical findings. The proposition says why the standard architecture fails and what the mapping changes; the findings say what the two fixes do in the experiments of their sources.

**Why the standard architecture fails.** In the limit of [[Width to infinity with the learning rate to zero]] training, a coordinate multilayer perceptron trained under [[L2 loss with near-zero output at initialization|an L2 loss and a near-zero output at initialization]] is approximated by kernel regression with its [[neural tangent kernel]], and each component of the training error decays at a rate set by its eigenvalue. The eigenvalues of the standard kernel decay rapidly with frequency, so the high-frequency components of a signal converge so slowly that the network effectively never fits them — the [[Spectral bias]] of the coordinate MLP. A Fourier feature mapping changes this: the kernel the mapping induces depends only on the difference of its two inputs, and the composed kernel is stationary with a bandwidth the mapping sets.

![[A Fourier feature mapping makes the composed neural tangent kernel stationary]]

The proposition is about the kernel functions and their composition; what it describes is the limit in which training is kernel regression, not a network of finite width trained at a finite learning rate. What the experiments then show is that the mechanism carries:

![[Fourier features overcome spectral bias in coordinate MLPs]]

In one-dimensional regression a narrow kernel converges on the low-frequency components and essentially never on the high ones, a wide kernel converges on all of them, and too wide a kernel overfits; across image regression, 3D shape regression, computed tomography, MRI reconstruction and inverse rendering, every mapping tested improves the results of the coordinate MLP, with random Gaussian features best.

**The periodic activation.** The SIREN paper reports that the sine activation lets one network represent a signal and its derivatives:

![[A SIREN fits a signal and its derivatives from supervision on the derivatives alone]]

The mechanism the source gives is structural: the derivative of the sine is a cosine, a phase-shifted sine, so every derivative of a SIREN is itself a SIREN and can be supervised with complicated signals ([[Sine activation]], Section 3.1). The source demonstrates this on images, video, audio, signed distance functions and the Poisson, Helmholtz and wave equations; it states no theorem, and its footnote 1 on the initialization of Section 3.2 says the formalization of the distribution of output frequencies throughout sirens "proves to be a hard task and is out of the scope of this work".

**What is not specific to the architecture.** Neither source analyses how a network fitted to samples generalizes for this setting; what the wiki holds on generalization is stated on its own pages. The [[Spectral bias]] page carries the general phenomenon; this page carries what the two sources say about it for coordinate inputs.

## Open questions

The sources leave the setting open in the places they say so.

- **No approximation theory for the SIREN.** [[sitzmann2020implicit]] states no approximation guarantee for the sine activation on signals, and its footnote 1 on the initialization of Section 3.2 says the formalization of the distribution of output frequencies throughout sirens "proves to be a hard task and is out of the scope of this work". What class of signals a SIREN represents at a given width, and at what rate, is not in the wiki.
- **The kernel analysis stops at the lazy regime.** The proposition above holds in the limit of [[Width to infinity with the learning rate to zero]]; the experiments of [[tancik2020fourier]] train finite networks with Adam, and the paper's own Appendix A.1 notes that its theoretical loss approximation holds for SGD and not for the optimizer it uses. What happens to the convergence of the high frequencies at finite width and a practical learning rate is not stated.
- **The scale of the mapping is a tuned hyperparameter.** The source tunes the scale of the frequency distribution on held-out data and reports that too wide a mapping overfits; no principle in the wiki says how to choose it for a signal whose spectrum is not known.
- **Derivative supervision beyond the experiments.** The SIREN results on the Poisson, Eikonal, Helmholtz and wave equations are the experiments of Sections 4.1 to 4.3 of the paper, which the paper presents as prototypes of boundary value problems its framework is capable of solving robustly; a theory of when a network supervised only through a differential equation converges to its solution is not in the wiki. The planned page [[Physics-informed neural networks]] is where that analysis is expected to live.

---
type: concept
summary: Random recurrent rate networks have a stable fixed point at low gain and a chaotic state above a critical gain when inhibition is strong enough, with fluctuations that grow continuously from zero at the transition.
home: "[[Architectures]]"
prerequisites: ["[[Recurrent networks]]", "[[Dynamical mean-field theory]]"]
frameworks: ["[[Dynamical mean-field theory]]", "[[Random matrix theory]]"]
models: []
architectures: ["[[Recurrent networks]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> A random recurrent rate network with Gaussian connections and a threshold-linear transfer function has a stable fixed point when the connection gain is small and, when the gain is large and the mean inhibition is strong enough to keep the activity bounded, an asynchronous chaotic state; with weaker inhibition the mean activity diverges. Its fluctuations vanish continuously at the transition, and a sharp enough threshold power law has no stable fixed point at any finite gain.

A **random recurrent network** with fixed random connections is the simplest setting in which the activity of a network is a dynamical system rather than a function fitted to data. Each unit receives a sum of many independent connections, so the gain — the scale of those connections, whose variance is $g^2/N$ — sets the size of the input that a unit receives from the rest of the network. At small gain the network settles to a fixed point. At large gain the fixed point is unstable and, when the mean inhibition is strong enough to bound the activity, the network fluctuates indefinitely: it is chaotic. A sharp enough threshold power law is an exception, with no stable fixed point at any finite gain. The transition between the two is a phase transition of the kind statistical mechanics studies, and its critical behaviour can be calculated in the limit of many units ([[kadmon2015transition]]). This page states the theory for rate-based networks with fixed random connections. It does not say that a trained recurrent network of the kind used for sequences is chaotic, and it does not state the theory for gated architectures.

## Intuition

Write the state of the network as $N$ local fields $h_i(t)$, one per unit, and let each field relax towards the input it receives from the other units and from outside ([[Random recurrent rate network]]). Around a fixed point, the response of the network to a small perturbation is linear: the perturbation is multiplied at every step by the connection matrix, weighted by the derivative of the transfer function at the fixed point. If the largest eigenvalue of that weighted matrix is below one, the perturbation decays and the fixed point is stable. If it is above one, the perturbation grows ([[kadmon2015transition]], Section III.3).

In the models the source solves, the growth is stopped by the nonlinearity: a unit below threshold is silent, and a unit above threshold has a transfer function that is a power of the field. A perturbation that would grow without bound therefore pushes the network into a state in which the fields fluctuate. In the threshold-linear case the mean activity stays finite only when the uniform inhibition is strong enough that Eq. (47) of the source holds; with weaker inhibition it diverges. For a nonlinear transfer function the source has no such criterion, and it says explicitly that this argument does not hold. That fluctuating state is the chaotic state: the fields of nearby trajectories separate exponentially, the autocorrelation of the activity decays, and the activity of different units is weakly correlated ([[kadmon2015transition]], Section IV).

The gain at which this happens depends on the transfer function, because the derivative of the transfer function at the fixed point is what the perturbation is multiplied by. For the threshold-linear function the calculation can be done by hand: at the critical point half of the Gaussian field lies above threshold, so the mean squared derivative is $1/2$, and the critical gain is the value at which the gain squared times that number equals one ([[kadmon2015transition]], Section V.1). The next section carries out that calculation.

## The smallest model that shows it

The smallest model is one inhibitory population of $N$ units with a threshold-linear transfer function and a constant external input. It is the one-population case of the definition below, with $\bar g<0$ and $\varphi(h)=[h]_+$.

![[Random recurrent rate network]]

The network has no data, no loss and no training: the connections are drawn once and held fixed, and the dynamics are the whole of the model. The external input keeps the network active, and the inhibitory mean connection keeps the mean activity from growing without bound. The parameter that is varied is the gain $g$ of the connection fluctuations. The source solves the mean-field equations of this model in the limit of many units and finds a single critical value ([[kadmon2015transition]], Section V.1).

![[A threshold-linear inhibitory population becomes chaotic above gain square root two]]

Below the critical gain the activity settles to a fixed point, whose mean and variance the source computes from the mean-field equations. Above it, the fixed point is unstable and the network fluctuates; the chaotic state is bounded when the inhibition is strong enough, and otherwise the mean activity diverges ([[kadmon2015transition]], Section V.3). The chaotic state is not a limit cycle: it is an asynchronous state whose autocorrelation decays over a time that grows as the transition is approached.

The same model shows what a sharp transfer function does. If the transfer function rises as a power $\nu$ above threshold, the fixed-point stability condition contains the average of a power of the field near zero. For $\nu\le 1/2$ that average diverges, so no finite gain can stabilize the fixed point at all ([[kadmon2015transition]], Section V.2).

![[A threshold power-law transfer function with exponent at most one half has no stable fixed point at any finite gain]]

The result is a statement about the limit of many units. A finite network has a smallest positive field, so the source expects a fixed point to be stable at small enough gain there; the divergence is a property of the limit ([[kadmon2015transition]], Section V.2). The two results together show that the phase diagram is not universal in the shape of the transfer function: a threshold-linear function has a stable phase, and a sharp enough power law does not.

## Formal statement

The general criterion behind these examples is a linear stability condition on the fixed point. It is stated for a network of one population here; the source derives it for several populations, and the matrix in the condition then has a row and a column for each population ([[kadmon2015transition]], Section III.3).

![[The fixed point of a random recurrent rate network loses stability to chaos when the gain-weighted derivative matrix exceeds one]]

For one population the condition is $g^2\langle(\varphi')^2\rangle<1$, where the average is over the fixed-point distribution of the local fields. The threshold-linear model satisfies it at $g<\sqrt{2}$ and violates it above, which is the result of the previous section. The condition is not a proof that the state above the threshold is chaotic: it says that the fixed point is unstable, and the source identifies this instability with the transition to asynchronous chaos by solving the dynamics above it ([[kadmon2015transition]], Section IV).

Near the transition the chaotic state is small, and its properties can be found by expanding the mean-field equations in the distance from the critical gain. The result is a set of critical exponents ([[kadmon2015transition]], Section VII.1).

![[The largest Lyapunov exponent at the onset of chaos grows linearly with the distance from the critical gain]]

The exponent of the amplitude depends on the transfer function, but the relaxation time and the Lyapunov exponent do not: the time scale diverges as the inverse square root of the distance, and the exponent vanishes linearly. The source argues that the same critical behaviour holds for networks of several populations, with the leading fluctuation along the critical eigenvector of the stability matrix ([[kadmon2015transition]], Section VII.2). It also notes that a transfer function with the symmetry $h\to-h$, such as a tanh, has a different exponent, because the amplitude of the fluctuations vanishes at the transition in that symmetric case (Section VII.1).

## Evidence and limits

The four statements above are mean-field results. They assume the limit of many units and a fixed random connectivity whose connections have Gaussian statistics, and the source derives them by a dynamic mean-field theory rather than by a rigorous proof ([[kadmon2015transition]], Sections III and IV). The derivation assumes that the local fields are Gaussian, which is exact in the limit for the models considered, and it is a mean-field calculation rather than a proof. The source states that a direct rigorous proof of the reality of the ground-state energy of the stability problem is still missing (Section IV).

The predictions are checked by numerical simulation of the full network. The source reports that simulations of a single inhibitory population reproduce the mean-field autocorrelation of the chaotic state and the predicted Lyapunov exponents at gains above the critical value ([[kadmon2015transition]], Section V.5), and that simulations of an excitatory-inhibitory network reproduce the critical scaling ([[kadmon2015transition]], Section VII.2). Those simulations are at a few thousand units and over a finite time; they support the mean-field calculation but do not establish the limit.

The statements are about rate dynamics, not about the discrete-time recurrent networks that are trained on sequence data. In a rate network the state is a vector of continuous fields that relaxes in continuous time, and the connections are not trained. The theory therefore says nothing directly about the dynamics of a trained LSTM or GRU, and the source does not claim that it does. The source does extend the analysis to a spiking model with slow synapses, where a sharp transition from stationary firing to slow chaotic rate fluctuations emerges when the synaptic time constant is long compared with the mean inverse firing rates; with finite synaptic time constants the transition is smoothed into a crossover ([[kadmon2015transition]], Section VIII), but that extension is outside the four statements on this page.

The critical behaviour is derived for threshold power-law transfer functions and confirmed numerically for two exponents. The source argues that the exponents are shared by networks of several populations ([[kadmon2015transition]], Section VII.2), but it does not prove that they are universal for every continuous threshold function. In general the value of the critical gain, like the exponent of the amplitude but unlike the exponents of the relaxation time and of the Lyapunov exponent, depends on the transfer function, and it also depends on the mean inhibition ([[kadmon2015transition]], Section V.1).

The model ([[Random recurrent rate network]]) has no data and no target, so there is no generalization error to report and no training algorithm to compare. That is a limit of the setting as well as a simplification: the transition is a property of the autonomous dynamics of a fixed random network, and a statement about it does not by itself say how a trained network of the same architecture behaves.

No figure in this wiki plots the transition: the figures that exist are about supervised learning, kernels and training dynamics, and none of them computes the activity of a random recurrent network. The page therefore shows no figure, and this is the one warning that remains.

## Relation to other ideas

The transition is the recurrent-network case of the [[Edge of chaos]]: the boundary between an ordered phase, in which perturbations die out, and a chaotic phase, in which they grow. In a feed-forward network at initialization a critical point of the same kind separates a regime in which signals decay with depth from one in which they grow, an analogy the source draws with the chaotic state of recurrent networks ([[kadmon2015transition]], Section I), and it is analysed with the mean-field theory of [[Signal propagation at initialization]]. The object that is followed is different — the activity of one network in time here, the distribution of activations and gradients across layers there — but the linearization and the gain are the same idea.

The method is the [[Dynamical mean-field theory]]: in the limit of many units the local field of one unit becomes a Gaussian process whose covariance is determined self-consistently by the averaged activity of the population. On this page the process is the activity of the network; in the training theory the same method follows the kernels of a network as it learns. The source reads the stability matrix as the eigenvalue spectrum of a random matrix of effective couplings that incorporate the local gains from linearizing around the fixed points, and those gains are correlated with the random connections (Section IX); [[Random matrix theory]] gives the spectrum of such a matrix ([[kadmon2015transition]], Section IX).

The chaotic phase is the regime in which a random recurrent network is a rich dynamical system rather than a fading memory. The source motivates the study by reservoir computing, which uses the intrinsic dynamics of a random network to represent temporal signals, and reports that the dynamics is most useful near the transition, where the fluctuations are slow ([[kadmon2015transition]], Section I). That is a motivation for studying the transition, not a result of the four statements above, and this page does not state it as one.

The [[Recurrent networks]] page describes the architecture that is trained on sequences; this page describes what a random network of that architecture does before any training. The two are connected by the gain: the source studies the activity near the transition because its fluctuations are slow ([[kadmon2015transition]], Section I), and a trained recurrent network is a different object whose weights are chosen rather than drawn. What a trained recurrent network computes, and whether training moves it towards or away from the edge, is not answered by the results here.

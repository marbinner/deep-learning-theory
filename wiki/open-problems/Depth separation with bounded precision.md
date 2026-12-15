---
type: open-problem
summary: "Which depth separations for smooth targets survive rounding every weight and intermediate activation to a fixed number of bits?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> Which depth separations for smooth targets survive when every weight and every intermediate activation of the approximating network is rounded to a fixed number of bits?

> [!notation]
> - $\nu$ — the number of bits to which every weight is rounded.
> - $\mu$ — the number of bits to which every intermediate activation is rounded.
> - $N_{\mathrm{shallow}}$, $N_{\mathrm{deep}}$ — the cost of a shallow and a deep quantized network at the given accuracy and bit widths.

## The question

A depth separation compares two network architectures at the same approximation accuracy: a target on which every network of one depth needs many more parameters or units than a network of another depth. For smooth targets the known separations are proved for real-valued networks whose weights are real numbers and whose intermediate activations are computed exactly. For example, on a radial sine target under the standard Gaussian measure, a depth-2 ReLU network whose parameters are bounded by $A(d+\log(1/\varepsilon))$ needs exponential width to approximate to error $\varepsilon$, while a depth-3 network with polynomially many units and parameters bounded by the same quantity meets the same accuracy ([[#What is known|below]]).

This page asks what happens when the implementation is finite-precision: every weight is rounded to a lattice with a fixed number of bits, and every intermediate activation is rounded to a lattice with a fixed number of bits. The question is not answered by any of the papers read here, and no paper states it as a formal conjecture. The literature instead proves results for either weights alone or parameters alone, with exact real activations.

Making the question precise requires fixing several choices that the existing papers treat differently. One must say what the precision is: a fixed number of fractional bits per weight and per activation, or a total memory budget shared by all weights; and whether that number is independent of width, depth, dimension and accuracy, or grows with them. One must say how the rounding is done: deterministic rounding to a fixed grid, stochastic rounding, or fixed-point arithmetic in which every product and sum is rounded. One must say what is rounded: only the weights, only the parameters stored at the start, every pre-activation and post-activation, or the output as well. One must say on which target class, domain and measure the error is measured: for instance a Sobolev or Hölder ball on the unit cube in a uniform or $L^2$ norm, or a radial target on $\mathbb{R}^d$ under the standard Gaussian measure. Finally, a separation needs a comparison: the same total number of bits, the same number of parameters, or the same width and depth with different precision.

## What is known

No paper read for this page proves a depth separation for smooth targets when intermediate activations are rounded. Four bodies of work cover the two halves separately: a smooth-target depth separation for real-valued networks, a weight-only quantization theory for one-dimensional Lipschitz targets, a bit-complexity theory for Sobolev targets whose parameters are quantized, and a weight-alphabet approximation theory for Sobolev targets.

### Depth separation without rounding

Bortolotto, Ganacim and Oliveira prove a separation between depth-2 and depth-3 ReLU networks for a smooth radial target on $\mathbb{R}^d$ in $L^2$ of the standard Gaussian measure, with a bound on the magnitude of the parameters. The target is $F_d(x)=\sin(4\pi\sqrt{d}\,\lVert x\rVert^2)$ in even dimensions $d$ above a threshold. Parameters are bounded in Euclidean norm for vectors and absolute value for scalars by $M_{d,\varepsilon}=A(d+\log(1/\varepsilon))$, where $A$ is a universal constant and $\varepsilon$ is the $L^2$ accuracy.

Every depth-2 network satisfying the parameter bound and the accuracy has exponential width:

![[A depth-2 ReLU network with bounded parameters needs exponential width for the radial sine target]]

In contrast, a depth-3 network reaches the same accuracy with polynomial width and parameters of the same order:

![[A depth-3 ReLU network approximates the radial sine target with polynomial width]]

The weights of these networks are real numbers bounded by $M_{d,\varepsilon}$, which itself grows with the dimension and with $\log(1/\varepsilon)$; they are not restricted to a fixed number of bits, and the intermediate activations are not rounded. The depth-2 lower bound holds only for networks whose parameters obey that bound; it does not rule out narrow depth-2 networks with larger weights. The proofs use the Hermite decomposition of Gaussian measure and a ridge-function lower bound, and the source says the results are formalized in Lean 4. The paper does not consider quantized weights or activations, so the separation is not a statement about fixed-precision networks.

### Weight quantization on the interval

Ou, Schenkel and Bölcskei study ReLU networks whose weights lie on a fixed-point binary grid while the activations remain exact real numbers. The class [[Quantized ReLU network class|$\mathcal{R}_{\kappa}^{a}(m,L)$]] consists of functions realized by feed-forward ReLU networks of width at most $m$ and depth at most $L$ whose weights and biases have $a+1$ binary digits before and $\kappa$ binary digits after the binary point; on the interval they write $\mathcal{R}_{\kappa}^{1}(m,L)$. The target class is the set of 1-Lipschitz functions on $[0,1]$ bounded by one, the [[Target in a Hölder ball on the unit cube|Hölder ball]] of smoothness index $1$ and radius $1$ in dimension $1$, and the error is the [[Minimax approximation error|minimax uniform approximation error]].

The numerical precision of the weights alone gives a lower bound independent of width:

![[The numerical precision of quantized weights bounds the uniform approximation error from below]]

Combining this bound with a minimum-memory bound and a VC-dimension bound, together with the upper bound of Theorem 5.1, gives three regimes in the precision $\kappa$. In the under-quantization regime the error decreases exponentially with depth and precision:

![[The minimax error of quantized ReLU networks decays exponentially in the under-quantization regime]]

In the proper-quantization regime the error scales as the reciprocal of the total number of bits stored in the weights, up to constants, and the family is memory-optimal:

![[The minimax error of quantized ReLU networks decays polynomially in the proper-quantization regime]]

![[Quantized ReLU networks achieve memory optimality in the proper-quantization regime]]

In the over-quantization regime the error saturates at a band set by the network's capacity and further precision does not improve it:

![[The minimax error of quantized ReLU networks saturates in the over-quantization regime]]

The paper also proves a depth-precision tradeoff: high-precision weights can be replaced exactly by low-precision weights of greater depth, and the transformation preserves memory optimality by a constant factor in the bit count:

![[A higher-precision quantized ReLU network is realized by a deeper lower-precision network]]

Finally, at a fixed total weight-storage budget and fixed precision, deeper networks have a larger proper-quantization regime than wider ones:

![[A fixed memory budget favors deep quantized ReLU networks over wide ones]]

These results show that depth helps quantization in two ways: deeper networks have a smaller numerical-precision lower bound $2^{-L\kappa}$, and at fixed weight memory they have a wider memory-optimal precision regime.

### Bit complexity of Sobolev approximation

Mao and Xu measure approximation by the number of binary bits needed to specify a function, using the [[Dyadic entropy number|dyadic entropy number]] and the [[L2 Sobolev space|L2 Sobolev space]]. They show that the minimal uniform error of any encoding into a fixed number of bits equals the metric entropy of the target class, and they compare parameter-based rates with bit-based rates.

For deep ReLU networks with real parameters bounded by $M=2^{C_{4}L}$, the parameter-based approximation rate on the Sobolev unit ball of order $s$ is superconvergent:

![[Deep ReLU networks approximate a Sobolev target at rate p to the minus 2s over d]]

When each parameter is instead stored in binary with a fixed number of bits per parameter, the reconstruction map from parameters to the network output has a Lipschitz constant of order $(L+1)(m+1)^{L+1}M^{L+1}$, which grows superexponentially with depth because $M=2^{C_{4}L}$ (at least as $2^{C_{4}L(L+1)}$), so the precision needed per parameter grows polynomially with the number of parameters. The resulting bit-based upper bound is weaker:

![[Binary encoding of deep ReLU networks gives a bit rate Nbits to the minus 2s over 3d]]

A metric-entropy lower bound applies to every binary encoding, regardless of architecture:

![[No binary encoding of a Sobolev unit ball beats Nbits to the minus s over d]]

For linearized shallow networks, by contrast, the bit-based upper bound has the same exponent as the lower bound, up to a logarithmic factor:

![[A linearized shallow network on a Sobolev space has a bit rate with exponent one half plus 2q plus 1 over 2d]]

These results do not prove a depth separation under bounded precision. The deep bit-based upper bound retains a gap to the information-theoretic lower bound, and the source says the parameter bound used in the construction is sufficient but not necessarily sharp. The model quantizes parameters only; the layers evaluate the quantized parameters in exact arithmetic and the intermediate activations are not rounded. The paper concludes that the parameter superconvergence of deep networks is offset by the bit cost of stable finite-precision representation, not that a separation survives it.

### Finite weight alphabets for Sobolev targets

Ding, Liu, Xiong and Shi prove the universal approximability of ReLU networks with a [[ReLU network with a finite set of weight values|finite set of weight values]] for targets in the unit ball of the $L^\infty$ Sobolev space of order $s$ on the unit cube. Each weight is stored by its index into an alphabet of $\Lambda$ distinct values, either equally spaced (linear quantization) or chosen freely (nonlinear quantization). For a fixed architecture independent of the target, the depth, number of weights and number of bits grow as follows:

![[A ReLU network with a finite set of weight values approximates every Sobolev target]]

For the equally spaced linear alphabet, the depth becomes logarithmic in $1/\varepsilon$ and the weight and bit bounds change as follows:

![[Linear quantization of ReLU weights preserves the Sobolev approximation rate]]

These are upper bounds from explicit constructions, with no matching lower bound for quantized networks; the source says the lower bound is still missing. The paper explicitly excludes quantized activations from its analysis, stating that with limited output precision the network cannot achieve arbitrary accuracy and the universal approximation property is lost. It proves no depth separation and gives no statement about rounding intermediate activations.

## What a solution would have to show

A solution would have to state and prove (or refute) a precise separation in a model that rounds both weights and intermediate activations. A formal statement would need at least:

- **A quantized network model.** A rule that replaces every weight by a value on a grid of $\nu$ bits, and a rule that rounds every intermediate activation to a grid of $\mu$ bits after each layer (and perhaps each multiplication or addition), with a specified rounding direction or stochastic rule. The bits may be fixed constants independent of width, depth, dimension and accuracy, or may grow with them; a result should say which.
- **A target class and norm.** A class of smooth targets, such as a Sobolev or Hölder ball on the unit cube or the radial sine target under the Gaussian measure, with the domain, measure and approximation norm fixed. If the target is smooth in high dimension, the smoothness order and dimension scaling must be stated.
- **Two architectures at comparable cost.** A shallow architecture (for example depth $2$ or any fixed depth) and a deep architecture, compared at the same accuracy $\varepsilon$ and with an explicit cost measure: width, number of parameters, total number of bits, or total memory. A separation should show that every shallow quantized network meeting the accuracy needs cost at least $N_{\mathrm{shallow}}(\varepsilon,\nu,\mu)$, while some deep quantized network meets it with cost at most $N_{\mathrm{deep}}(\varepsilon,\nu,\mu)$, with the two growing at different rates (for instance exponential versus polynomial in the dimension or inverse accuracy).
- **A precision regime.** A solution has to specify whether $\mu$ is fixed as $\varepsilon$ shrinks or grows like $\log(1/\varepsilon)$; Ding, Liu, Xiong and Shi note that with limited output precision the network cannot achieve arbitrary accuracy. It also has to say whether the bits per layer can depend on depth, as in the depth-precision tradeoff of Ou, Schenkel and Bölcskei, or whether a single bit width is imposed on all layers.

The existing results leave each of these pieces out of the separation setting. Bortolotto, Ganacim and Oliveira prove exponential versus polynomial width for a smooth radial target, but with real weights bounded by a growing quantity and exact activations. Ou, Schenkel and Bölcskei quantize weights and prove a depth-precision tradeoff and memory optimality, but on a one-dimensional 1-Lipschitz target, with exact activations, and without a width separation between two depths. Mao and Xu encode parameters in binary on Sobolev targets, but keep activations exact, and leave a gap between their deep bit upper bound and the metric-entropy lower bound. Ding, Liu, Xiong and Shi use a finite weight alphabet for Sobolev targets, but only prove upper bounds and explicitly exclude activation quantization.

A refutation is also a possible answer: if rounding every activation to $\mu$ bits forces a uniform error floor larger than a target accuracy, or if rounding destroys the exponential advantage of depth in a particular model, the precise statement and its proof would record that. A solution would have to show either that the separation persists with explicit rates in the bits, or that it fails and why.

An experiment could compare, for a smooth target and a fixed activation precision $\mu$, the width needed by depth-2 and depth-3 networks as the weight precision $\nu$ varies, with and without rounding of intermediate activations. No experiment in this wiki measures this, and the existing papers report no such measurement.

## Approaches tried

Bortolotto, Ganacim and Oliveira attack depth separation through Gaussian harmonic analysis. They decompose the radial target in Hermite polynomials and bound the correlation of ridge functions with high Hermite degrees, giving a width lower bound for depth-2 networks under a parameter bound; they construct a depth-3 network by composing a network for the squared norm with a network for the sine. Their approach reaches a smooth high-dimensional target and proves an exponential width separation, but it stops before any quantization: no weight grid, no activation rounding and no bit budget appear in the result.

Ou, Schenkel and Bölcskei attack finite-precision approximation through exact-real constructive approximation followed by rounding of weights. They combine an approximation theorem for unquantized networks, a quantization error bound, covering and packing arguments, and a VC-dimension argument to obtain lower and upper bounds, and they separate the behavior into three regimes of precision. They also use a sigma-delta-style construction to trade precision for depth, and show that this preserves memory optimality and that depth widens the proper-quantization regime at fixed weight memory. Their approach stops at one-dimensional Lipschitz targets and exact activations; the only precision it models is the precision of the weights.

Mao and Xu attack the problem through metric entropy and bit-complexity. They prove that the minimal worst-case error of any binary encoding is the dyadic entropy number of the target class, give bit rates matching the exponents of the lower bounds up to logarithmic factors for shallow ReLU networks on Barron spaces and for linearized shallow networks on Sobolev spaces, while leaving a gap for shallow networks on spectral Barron spaces, and analyze deep ReLU networks through the Lipschitz constant of the map from parameters to network output. For deep networks they find that a parameter-based superconvergence rate does not translate into the same bit-based rate because the parameters must be stored with growing precision. Their approach reaches Sobolev targets and quantized parameters, but stops before rounding intermediate activations and before proving a depth separation; their deep bit bound also remains above the metric-entropy lower bound.

Ding, Liu, Xiong and Shi attack quantized approximation by constructing networks with a finite alphabet of weight values. They approximate the target by local Taylor polynomials on a grid, implement multiplication and weights by sub-networks whose weights take only a few values, and count depth, weights and bits. They obtain upper bounds for a fixed architecture and for a function-dependent architecture on the interval, with linear and nonlinear alphabets. Their approach stops at upper bounds: the source notes that a matching lower bound is missing, and it explicitly leaves quantized activations out of its model because limited output precision would prevent arbitrary accuracy.

No paper read here combines a smooth-target depth separation with a model that rounds both weights and intermediate activations to a fixed number of bits. The question therefore remains open.

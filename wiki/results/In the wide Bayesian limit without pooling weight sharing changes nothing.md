---
type: result
kind: theorem
summary: In the infinite-channel limit without pooling, the Gaussian process of a convolutional network is the one of the locally connected network with the same topology, so weight sharing changes nothing.
rigor: proved
provenance: published
source: "[[novak2019bayesian]]"
locator: "Section 2.2.3, Eq. (11); Section 5.1; Appendix F.4, Theorem F.6"
assumes: ["[[Convolutional network (definition)]]", "[[Infinitely many channels]]"]
uses: ["[[Neural network Gaussian process (definition)]]"]
independent-of: [data, target, algorithm]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Let a convolutional network of [[Convolutional networks]] have no pooling layer, let its nonlinearity be absolutely continuous with an exponentially bounded derivative, in the sense of the source's condition for the convergence below, and let its number of channels in every hidden layer grow without bound, with the filter weights and biases drawn from the Gaussian prior of the source. Then its outputs converge in distribution, and the [[Neural network Gaussian process (definition)|Gaussian process]] they converge to is the same as the Gaussian process of the locally connected network with the same connectivity pattern and no weight sharing: the two have the same covariance between the outputs at every pair of inputs. Weight sharing therefore changes nothing in this limit, and neither does the translation equivariance that it gives the layers.

```quote
The CNN-GP predictions without spatial pooling in §3.1 and §3.2.2 depend only on sample-sample covariances, and do not depend on pixel-pixel covariances. LCNs destroy pixel-pixel covariances: $\left[K_{\infty}^{L}\right]_{\alpha,\alpha^{\prime}}^{\text{LCN}}\left(x,x^{\prime}\right)=0$, for $\alpha\neq\alpha^{\prime}$ and all $x,x^{\prime}\in\mathcal{X}$ and $L>0$. However, LCNs preserve the covariances between input examples at every pixel: $\left[K_{\infty}^{L}\right]_{\alpha,\alpha}^{\text{LCN}}\left(x,x^{\prime}\right)=\left[K_{\infty}^{L}\right]_{\alpha,\alpha}^{\text{CNN}}\left(x,x^{\prime}\right)$. As a result, in the absence of pooling, LCN-GPs and CNN-GPs are identical.
```

> [!notation]
> - $\mathrm{LCN}$ — a locally connected network: the same connectivity pattern as a convolutional network, with its own coefficients at every spatial position instead of one shared kernel.
> - $K^L_\infty$ — the limiting activation covariance of layer $L$, as the number of channels of every hidden layer grows without bound.

## Proof

In the source, Section 5.1, from the derivation of Sections 2 and 3. Without pooling the outputs of the last convolutional layer are read out pixel by pixel, so the covariance of the outputs at two inputs is a sum over pixels of the covariance of the activations at the same pixel of the two inputs. A locally connected network has, at every pixel, its own coefficients, so the activations at two different pixels are uncorrelated and the cross-pixel covariances vanish; the same-pixel covariances are the ones the shared-weight network has, because the sum over the shared kernels at one pixel is the same as the sum over the unshared ones at that pixel. The two Gaussian processes therefore have the same covariance and, being Gaussian with the same mean, the same law.

## Remarks

- The statement is about the Bayesian infinite-channel limit with no pooling: the equivariance of the layers is a property of the intermediate representations only, and the outputs of the network are not translation equivariant, which is why the limit cannot see it. The source says so plainly (Section 5.3).
- The source confirms the same equivalence experimentally in trained networks in the limit of large width (Figures 2 and 6(b)), and by the convergence of Monte Carlo estimates of the kernel of the two architectures to the same Gaussian process, modulo a scaling of the output (Figures 5 and 10); it adds that a locally connected network with pooling gives the same Gaussian process as a convolutional network whose top layer is vectorized, up to a scaling of the output.
- The equivalence is not a claim that the two architectures train the same way. The source reports that carefully tuned finite stochastic-gradient-trained convolutional networks do beat their Gaussian process on CIFAR-10, an observation specific to CNNs and not FCNs or LCNs (Section 5.3), and conjectures that equivariance is the reason; that conjecture is [[Equivariance may explain why a finite convolutional network beats its infinite-channel limit]].
- The source's symbols are `LCN` for the locally connected network, `CNN` for the convolutional one, `$K^L_\infty$` for the limiting activation covariance and `$\alpha,\alpha'$` for the spatial indices of two pixels; this wiki keeps `LCN` and writes the covariance as in the quote above, and reads the set of inputs and an element of it with the wiki's own symbols.
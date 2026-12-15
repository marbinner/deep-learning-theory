---
type: result
summary: A Fourier feature mapping makes the kernel induced by the input mapping, and the neural tangent kernel composed with it, stationary, with a bandwidth the mapping's frequencies and amplitudes set.
rigor: proved
kind: proposition
provenance: published
source: "[[tancik2020fourier]]"
locator: "Sections 4 and 5, Equations (5) to (8)"
assumes: ["[[Dense low-dimensional coordinate inputs]]", "[[L2 loss with near-zero output at initialization]]", "[[Width to infinity with the learning rate to zero]]", "[[Squared loss]]", "[[Wide hidden layers]]"]
architectures: ["[[Multilayer perceptron]]"]
shows: ["[[Spectral bias]]"]
review: draft
---

A Fourier feature mapping sends each input through a fixed set of sinusoids with chosen frequencies and amplitudes. The kernel induced by this mapping depends only on the difference of its two inputs. For a coordinate MLP, trained under [[L2 loss with near-zero output at initialization|the conditions the source states]], in the limit of [[Width to infinity with the learning rate to zero]] training is approximated by kernel regression with the kernel $h_{\mathrm{NTK}}(\gamma(\mathbf{v}_i)^\top\gamma(\mathbf{v}_j))$, and the composed neural tangent kernel is therefore stationary, $h_{\mathrm{NTK}} \circ h_\gamma$ (Equation 8). The mapping tunes the spectrum of the composed kernel: in the family of Section 5 with $b_j = j$ and $a_j = 1/j^p$, a smaller $p$ is a higher-frequency mapping with a slower spectral falloff, whose composed kernel has a wider spectrum and whose network converges faster for the high-frequency components.

```quote
The function $\gamma$ maps input points $\mathbf{v}\in[0,1)^{d}$ to the surface of a higher dimensional hypersphere with a set of sinusoids: [...] Because $\cos(\alpha-\beta)=\cos\alpha\cos\beta+\sin\alpha\sin\beta$, the kernel function induced by this mapping is: [...] Note that this kernel is stationary (a function of only the difference between points). [...] In our case, $\mathbf{x}_{i}=\gamma(\mathbf{v}_{i})$ so the composed kernel becomes: [...] Thus, training a network on these embedded input points corresponds to kernel regression with the stationary composed NTK function $h_{\mathrm{NTK}}\circ h_{\gamma}$ . [...] Higher frequency mappings (lower $p$) result in composed kernels with wider spectra, which enables faster convergence for high-frequency components.
```

## Proof

In the source, by expanding the cosine of a difference. Equation (6) shows that the feature kernel is a sum of cosines of the frequency vector applied to the difference of the inputs, and Equation (8) composes it with the neural tangent kernel. The composition is exact for the kernel functions of Equations (6) and (8); what it describes is the limit in which training of the network is kernel regression, the setting the source states in Section 3.

## Remarks

- A stationary kernel acts as a convolution over the input domain, so its spectrum controls which frequencies the network can fit. In the tasks of Section 6 the paper tunes the scale of the frequencies on a held-out set of signals (Section 6.2); the source's reason for not wanting a kernel whose spectrum is too wide is the signal-processing one of Section 4 — reconstructing a signal with such a kernel causes high-frequency aliasing — and the experiments of Section 5 and Appendix A.4 show it: a mapping whose frequencies have too much power at high frequencies overfits, and the test-set loss of the 1D experiments of Figure 3 is lowest at $p=1$, where the mapping has limited power in higher frequencies.
- The stationarity of the composed NTK is a property of the kernel functions of Equations (6) and (8) and of the composition in Equation (8); the claim that training a network on the embedded points corresponds to kernel regression with this kernel holds under the conditions the source states in Section 3 — the [[L2 loss with near-zero output at initialization|L2 loss and the near-zero initialization]], and the limit of [[Width to infinity with the learning rate to zero|the width to infinity and the learning rate to zero]] — not of a network of finite width trained at a finite learning rate.
- The bandwidth of the composed kernel is set by both the frequencies and the amplitudes of the mapping: the squared amplitudes are the Fourier series coefficients, at the Fourier basis frequencies, of the kernel function the mapping approximates — the feature kernel of Equation (6) — as the source says after it. The statement of Section 5 that a lower $p$ widens the composed spectrum is within the family in which the frequencies grow with the index and the amplitudes fall as $1/j^p$, where a smaller $p$ both lowers the falloff of the amplitudes and keeps the frequencies.

> [!notation]
> - $\gamma$ — the Fourier feature mapping of the source: it sends an input to the sinusoids of Equation (5) with the source's frequencies and amplitudes.
> - $\mathbf{v}$ — an input of the source, a point of $[0,1)^{d}$; $\mathbf{v}_i$ is the $i$-th training input.
> - $h_\gamma$ — the kernel the mapping induces, a function of the difference of its two inputs (Equations 6 and 7); $h_{\mathrm{NTK}}$ is the scalar function of the dot product that the NTK of the MLP is, and $h_{\mathrm{NTK}} \circ h_\gamma$ the composed kernel of Equation (8).
> - $a_j$, $\mathbf{b}_j$ — the amplitude and the frequency vector of the $j$-th sinusoid of the mapping (Equation 5); $p$ is the power of their falloff in the family of Section 5.

---
type: result
summary: In ReLU networks trained on sums of sinusoids and on MNIST, the Fourier components at lower frequencies are fitted before those at higher frequencies.
rigor: empirical
provenance: published
source: "[[rahaman2019spectral]]"
locator: "Section 3, Experiments 1 to 4"
uses: ["[[Frequency of a function]]", "[[Spectral error at a frequency]]"]
review: draft
---

In the experiments of the paper, ReLU networks trained by gradient descent tend to fit the components of the target at lower frequencies before the components at higher frequencies. The paper reports this in three settings.

```quote
We now present experiments showing that networks tend to fit lower frequencies first during training. We refer to this phenomenon as the spectral bias, and discuss it in light of the results of Section 2. [...] The result is that lower frequencies (i.e. smaller $k_{i}$’s) are regressed first, regardless of their amplitudes. [...] We observe that the lower frequencies are more robust to parameter perturbations than the higher frequencies.
```

- On synthetic targets that are sums of sinusoids at frequencies 5, 10, ..., 50, sampled at 200 equally spaced points in the unit interval, the normalized Fourier amplitude at the lower frequencies rises first. This holds both when every frequency has the same amplitude and when the higher frequencies have larger amplitudes.
- On MNIST with a radial sinusoidal noise added to a binary target, the validation loss is harmed by low-frequency noise and hardly by high-frequency noise. When the noise is a sum of the eigenfunctions of the Gaussian RBF kernel with weights $(n/N)^{2}$ that grow with the index `n`, an index that is a proxy for frequency because each eigenfunction resembles a sinusoid whose frequency rises with `n` and whose eigenvalue falls, the validation loss dips at the point where the true target has been fitted and the high-frequency noise has not.
- After training, the lower-frequency components of the network are more robust to random perturbations of its parameters than the higher-frequency components.

> [!notation]
> - $N$ — the number of available samples; the source writes it `N` in the weights $(n/N)^{2}$ of the noise of the second setting, with `n` the index of the eigenfunctions it weights.

## Method

The synthetic network is six layers deep and 256 units wide, trained with full-batch Adam on the mean squared error for 80,000 steps. The target is sampled at 200 equally spaced points and the Fourier amplitude at each target frequency is normalized by the target amplitude, averaged over ten draws of the phases. The MNIST experiment adds a radial sinusoid of a chosen frequency and amplitude to the target and measures validation loss against the uncorrupted target; a second version uses eigenfunctions of the Gaussian RBF kernel on the MNIST inputs as the frequency basis. The perturbation experiment trains the same network on frequencies 10, 15, ..., 50 and perturbs the parameters by random directions of a given size, averaged over 100 directions.

## Remarks

The paper calls the observation the *spectral bias*. It studies full-batch training; the MNIST experiment adds noise to the target rather than to the inputs. The authors argue that the order follows from the power-law Fourier spectrum of ReLU networks and from the growth of the weights during training, which is the subject of [[The Fourier spectrum of a ReLU network decays as a power of the frequency]].
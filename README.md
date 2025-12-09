# OPVSim - Organic Photovoltaic Particle Simulation

A 2D particle simulation for modeling charge generation and transport in organic photovoltaic (OPV) solar cells. Built on the same high-performance engine as [ParticleSim](https://github.com/PMantix/ParticleSim).

---

## Features

### Core Physics
- **Barnes-Hut Quadtree**: Efficient O(N log N) Coulomb force calculations
- **Parallel Simulation**: Rayon-based multi-threading
- **Exciton Dynamics**: Generation, diffusion, and dissociation at donor/acceptor interfaces
- **Polaron Transport**: Electron and hole hopping between molecular sites

### Species Types
- **Electron**: Free negative polaron in acceptor phase (blue)
- **Hole**: Free positive polaron in donor phase (red)
- **Exciton**: Bound electron-hole pair (yellow)
- **DonorSite**: Donor material (P3HT, PTB7, etc.) - orange
- **AcceptorSite**: Acceptor material (PCBM, ITIC, etc.) - purple
- **Cathode/Anode**: Electrode layers for charge extraction

### Visualization
- Real-time particle rendering with species-specific colors
- Electric field visualization
- Charge density plots
- Current extraction monitoring

---

## Units

Same as ParticleSim:
- Length: angstroms (Å)
- Time: femtoseconds (fs)
- Charge: elementary charge (e)
- Mass: atomic mass units (amu)
- Energy: eV for HOMO/LUMO levels

---

## Getting Started

1. **Install [Rust](https://www.rust-lang.org/tools/install)**
2. **Clone this repository**
3. **Build and run:**
   ```sh
   cargo run --release
   ```

---

## OPV Physics Overview

### Photocurrent Generation Process
1. **Photon Absorption** → Creates excitons in donor phase
2. **Exciton Diffusion** → Random walk (~10 nm diffusion length)
3. **Exciton Dissociation** → At D/A interface → free electron + hole
4. **Charge Transport** → Polarons hop through their respective phases
5. **Charge Extraction** → Electrons to cathode, holes to anode

### Key Parameters
- **Exciton binding energy**: ~0.3-0.5 eV
- **Exciton lifetime**: ~1 ns
- **Exciton diffusion length**: ~10 nm
- **Dielectric constant**: ε_r ≈ 3-4 (organic materials)
- **Charge mobility**: 10⁻⁴ to 10⁻² cm²/Vs

---

## Status

🚧 **Work in Progress** 🚧

This is an early fork being adapted from Li-ion battery simulation. Many battery-specific features still need to be replaced with OPV equivalents.

### TODO
- [ ] Implement exciton generation (light absorption)
- [ ] Implement exciton diffusion and lifetime decay
- [ ] Implement D/A interface detection and exciton dissociation
- [ ] Add Marcus theory hopping for polarons
- [ ] Create OPV-specific scenarios (bilayer, bulk heterojunction)
- [ ] Add photocurrent measurement
- [ ] Update GUI for OPV parameters

---

## License

MIT License (same as ParticleSim)

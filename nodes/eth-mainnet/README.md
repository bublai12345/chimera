# Ethereum Node Setup using Reth on Google Cloud with Docker

This README documents the full setup process for running an Ethereum full node using [Reth](https://github.com/paradigmxyz/reth), containerized with Docker, and deployed on a Google Cloud VM. It includes tips for efficient syncing using a snapshot from [Merkle.io](https://merkle.io/snapshots).

---

## 🚀 Overview

1. Provision a GCP VM with recommended specs.
2. Attach a large external volume (≈3TB) for node data.
3. Install Docker & supporting tools.
4. Download & extract a Reth snapshot from Merkle.io.
5. Run Reth with Docker Compose.
6. Let Reth finish syncing the remaining blocks.

---

## 📦 Requirements

- Google Cloud account
- VM with:
  - **16 vCPUs**
  - **32 GB RAM**
  - **3 TB persistent disk** (mounted for Ethereum data)
  - **2.5 TB temporary disk** (mounted for snapshot download)
- Linux OS (Ubuntu 20.04+ recommended)
- Docker & Docker Compose
- `aria2c` for resilient downloading

---

## 🛠️ Step-by-Step Setup

### 1. Create the Google Cloud VM

- Choose **Ubuntu 20.04 LTS** or newer.
- Select **16 vCPUs** and **32 GB RAM**.
- Add a **3TB persistent disk** and attach it.
- Enable HTTP and HTTPS traffic (optional, if exposing RPC).

### 2. Mount the Persistent Disk

Assuming your external disk shows up as `/dev/sdb`:

```bash
# Mount the permanent data disk
sudo mkfs.ext4 -F /dev/sdb
sudo mkdir -p /mnt/external
sudo mount /dev/sdb /mnt/external

# Mount the temporary disk
sudo mkfs.ext4 -F /dev/sdc
sudo mkdir -p /mnt/tmp-reth-download
sudo mount /dev/sdc /mnt/tmp-reth-download
````

To persist after reboot (optional):

```bash
echo "/dev/sdb /mnt/external ext4 defaults,nofail 0 2" | sudo tee -a /etc/fstab
```

---

### 3. Install Docker & Docker Compose

```bash
# Update
sudo apt update

# Install Docker
sudo apt install -y docker.io

# Start & Enable
sudo systemctl start docker
sudo systemctl enable docker

# Install Docker Compose
sudo apt install -y docker-compose
```

Verify installation:

```bash
docker --version
docker-compose --version
```

---

### 4. Install `aria2c` for Resilient Downloads

```bash
sudo apt install -y aria2
```

---

### 5. Download & Extract Merkle.io Snapshot

Merkle.io recommends piping `wget` into `tar`, but it's unreliable due to long download times. Instead, use `aria2c` to download first, then extract.

```bash
# Make temp download dir
mkdir -p /mnt/tmp-reth-download

# Download snapshot (example URL)
aria2c -x 8 -s 8 -d /mnt/tmp-reth-download "http://check.the.url/t"

# Extract to target directory
mkdir -p /mnt/ethereum-data/mainnet

# Decompress according to the website. This command is an example.
tar --zstd -xf /mnt/tmp-reth-download/latest.tar.zst -C /mnt/ethereum-data/mainnet
```

---

### 6. Set Up Docker Compose

Place the following `mainnet.yml` in the project folder (same as this README):

---

### 7. Launch the Node

```bash
docker-compose -f mainnet.yml up -d
```

Reth will now start from the extracted snapshot and sync any remaining blocks.

---

## 📌 Notes

* Always extract the snapshot **directly** into the data directory used by Docker.
* If Docker complains about permissions, use `sudo` or add your user to the Docker group:

  ```bash
  sudo usermod -aG docker $USER
  ```

---

## 🧠 Resources

* [Reth GitHub](https://github.com/paradigmxyz/reth)
* [Merkle.io Snapshots](https://merkle.io/snapshots)
* [Docker Docs](https://docs.docker.com/)
* [aria2c Docs](https://aria2.github.io/)

<script setup lang="ts">
import { ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";

// Définition de l'interface correspondant au DiskInfo du Rust
interface DiskInfo {
  name: String;
  mount_point: string;
  total_space: number;
  available_space: number;
  is_removable: boolean;
}

const disks = ref<DiskInfo[]>([]);
const selectedDrive = ref("");
const targetDir = ref("C:\\Users\\Public\\Downloads"); // Chemin par défaut
const statusMessage = ref("");
const isLoading = ref(false);

// Fonction pour récupérer la liste des disques
async function refreshDisks() {
  try {
    disks.value = await invoke("get_disks");
    if (disks.value.length > 0) {
      selectedDrive.value = disks.value[0].mount_point;
    }
  } catch (error) {
    console.error("Erreur lors de la récupération des disques:", error);
  }
}

// Fonction pour lancer PhotoRec
async function startRecovery() {
  isLoading.value = true;
  statusMessage.value = "Demande d'autorisation administrateur...";
  
  try {
    const result = await invoke("run_photorec", { 
      drive: selectedDrive.value, 
      targetDir: targetDir.value 
    });
    statusMessage.value = result as string;
  } catch (error) {
    statusMessage.value = "Erreur: " + error;
  } finally {
    isLoading.value = false;
  }
}

onMounted(refreshDisks);
</script>

<template>
  <main class="container">
    <h1>PhotoRec Modern</h1>

    <div class="card">
      <label>1. Choisir le disque à scanner :</label>
      <select v-model="selectedDrive" :disabled="isLoading">
        <option v-for="disk in disks" :key="disk.mount_point" :value="disk.mount_point">
          {{ disk.name || 'Disque local' }} ({{ disk.mount_point }}) - {{ (disk.total_space / 1e9).toFixed(2) }} GB
        </option>
      </select>
      <button @click="refreshDisks" :disabled="isLoading">🔄</button>
    </div>

    <div class="card">
      <label>2. Dossier de destination :</label>
      <input v-model="targetDir" placeholder="Ex: D:\Recup" :disabled="isLoading" />
    </div>

    <button 
      class="btn-start" 
      @click="startRecovery" 
      :disabled="isLoading || !selectedDrive"
    >
      {{ isLoading ? "Scan en cours..." : "Lancer la récupération" }}
    </button>

    <p v-if="statusMessage" class="status">{{ statusMessage }}</p>
  </main>
</template>

<style scoped>
.container {
  padding: 2rem;
  font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;
}
.card {
  margin-bottom: 1.5rem;
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}
input, select {
  padding: 0.6rem;
  border-radius: 4px;
  border: 1px solid #ccc;
}
.btn-start {
  background-color: #0078d4;
  color: white;
  padding: 0.8rem 1.5rem;
  border: none;
  border-radius: 4px;
  cursor: pointer;
  font-weight: bold;
}
.btn-start:disabled {
  background-color: #ccc;
}
.status {
  margin-top: 1rem;
  padding: 1rem;
  background: #f0f0f0;
  border-left: 4px solid #0078d4;
}
</style>
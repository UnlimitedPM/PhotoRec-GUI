<script setup lang="ts">
import { ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

// --- INTERFACES ---
interface DiskInfo {
  name: string;
  mount_point: string;
  total_space: number;
  available_space: number;
  is_removable: boolean;
}

// --- ÉTAT DE L'APPLICATION (STATE) ---
// Configuration
const disks = ref<DiskInfo[]>([]);
const selectedDrive = ref("");
const targetDir = ref("C:\\Users\\Paul\\Desktop\\test"); // Dossier de destination par défaut

// Interface Graphique (GUI)
const isScanning = ref(false);
const scanProgress = ref(0);
const filesRecovered = ref(0);
const currentStatus = ref("Prêt à scanner");

// --- FONCTIONS ---

// 1. Récupérer la liste des disques via Rust
async function refreshDisks() {
  try {
    disks.value = await invoke("get_disks");
    if (disks.value.length > 0) {
      selectedDrive.value = disks.value[0].mount_point;
    }
  } catch (error) {
    console.error("Erreur lors de la récupération des disques:", error);
    currentStatus.value = "Erreur de lecture des disques.";
  }
}

// 2. Lancer la récupération
async function startRecovery() {
  if (!selectedDrive.value || !targetDir.value) return;

  // Réinitialisation de l'interface
  isScanning.value = true;
  scanProgress.value = 0;
  filesRecovered.value = 0;
  currentStatus.value = "Initialisation du scan en arrière-plan...";

  try {
    await invoke("run_photorec", { 
      drive: selectedDrive.value, 
      targetDir: targetDir.value 
    });
  } catch (error) {
    currentStatus.value = "Erreur de lancement : " + error;
    isScanning.value = false;
  }
}

// 3. Arrêter la récupération en cours
async function stopRecovery() {
  try {
    currentStatus.value = "Arrêt en cours... Déverrouillage des fichiers...";
    await invoke("stop_photorec");
    // L'événement 'photorec-done' sera déclenché par Rust une fois le déverrouillage terminé
  } catch (error) {
    console.error("Erreur lors de l'arrêt :", error);
  }
}

// --- CYCLE DE VIE (LANCEMENT DE L'APP) ---
onMounted(async () => {
  // On charge les disques au démarrage
  await refreshDisks();

  // ÉCOUTEUR 1 : Données en temps réel de PhotoRec
  await listen<string>('photorec-data', (event) => {
    const output = event.payload;
    
    // Découpage par ligne pour traiter les mises à jour
    const lines = output.split(/[\r\n]+/);

    for (const line of lines) {
      if (!line.trim()) continue;

      // A. Recherche de l'avancement (Secteurs lus)
      const sectorMatch = line.match(/(?:sector|secteur)\s+(\d+)\/(\d+)/i);
      if (sectorMatch) {
        const current = parseInt(sectorMatch[1], 10);
        const total = parseInt(sectorMatch[2], 10);
        if (total > 0) {
          scanProgress.value = Math.round((current / total) * 100);
          currentStatus.value = `Analyse en cours... ${scanProgress.value}%`;
        }
      }

      // B. Recherche du nombre de fichiers trouvés
      const filesMatch = line.match(/(\d+)\s+(?:fichiers?|files?)/i);
      if (filesMatch) {
        const newCount = parseInt(filesMatch[1], 10);
        if (newCount > filesRecovered.value) {
          filesRecovered.value = newCount;
        }
      }
    }
  });

  // ÉCOUTEUR 2 : Fin du scan (Naturelle ou forcée par le bouton Stop)
  await listen('photorec-done', () => {
    isScanning.value = false;
    scanProgress.value = 100;
    currentStatus.value = `Terminé ! ${filesRecovered.value} fichier(s) récupéré(s) dans ${targetDir.value}.`;
  });
});
</script>

<template>
  <main class="container">
    <header>
      <h1>Data Rescue GUI</h1>
      <p class="subtitle">Interface graphique propulsée par PhotoRec</p>
    </header>

    <section class="config-section" :class="{ 'disabled-section': isScanning }">
      <div class="card">
        <label>1. Choisir le périphérique à analyser :</label>
        <div class="input-group">
          <select v-model="selectedDrive" :disabled="isScanning">
            <option v-for="disk in disks" :key="disk.mount_point" :value="disk.mount_point">
              {{ disk.name || 'Disque' }} ({{ disk.mount_point }}) - {{ (disk.total_space / 1e9).toFixed(2) }} Go
            </option>
          </select>
          <button class="btn-icon" @click="refreshDisks" :disabled="isScanning" title="Rafraîchir les disques">🔄</button>
        </div>
      </div>

      <div class="card">
        <label>2. Dossier de destination des fichiers sauvés :</label>
        <input 
          type="text" 
          v-model="targetDir" 
          placeholder="Ex: C:\Users\Paul\Desktop\Recup" 
          :disabled="isScanning" 
        />
      </div>
    </section>
    <div class="action-buttons">
      <button 
        class="btn-start" 
        @click="startRecovery" 
        :disabled="isScanning || !selectedDrive || !targetDir"
      >
        {{ isScanning ? "Analyse en cours..." : "Démarrer la récupération" }}
      </button>

      <button 
        v-if="isScanning"
        class="btn-stop" 
        @click="stopRecovery" 
      >
        🛑 Arrêter
      </button>
    </div>

    <transition name="fade">
      <section class="dashboard" v-if="isScanning || scanProgress > 0 || currentStatus !== 'Prêt à scanner'">
        <h3>{{ currentStatus }}</h3>
        
        <div class="progress-bar-container">
          <div class="progress-bar" :style="{ width: scanProgress + '%' }"></div>
        </div>
        
        <div class="stats-grid">
          <div class="stat-card">
            <span class="stat-number">{{ scanProgress }}%</span>
            <span class="stat-label">Avancement</span>
          </div>
          <div class="stat-card">
            <span class="stat-number highlight">{{ filesRecovered }}</span>
            <span class="stat-label">Fichiers trouvés</span>
          </div>
        </div>
      </section>
    </transition>
  </main>
</template>

<style scoped>
/* --- STYLES GLOBAUX --- */
.container {
  max-width: 800px;
  margin: 0 auto;
  padding: 2rem;
  font-family: 'Segoe UI', system-ui, sans-serif;
  color: #333;
}

header {
  text-align: center;
  margin-bottom: 2rem;
}

h1 {
  margin: 0;
  color: #2c3e50;
}

.subtitle {
  color: #666;
  margin-top: 0.5rem;
}

/* --- CONFIGURATION --- */
.card {
  background: white;
  padding: 1.5rem;
  border-radius: 8px;
  box-shadow: 0 2px 8px rgba(0,0,0,0.05);
  margin-bottom: 1rem;
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  border: 1px solid #eaeaea;
}

label {
  font-weight: 600;
  color: #444;
}

.input-group {
  display: flex;
  gap: 0.5rem;
}

select, input {
  flex: 1;
  padding: 0.75rem;
  border: 1px solid #ccc;
  border-radius: 6px;
  font-size: 1rem;
  outline: none;
  transition: border-color 0.2s;
}

select:focus, input:focus {
  border-color: #007bff;
}

.disabled-section {
  opacity: 0.6;
  pointer-events: none;
}

/* --- BOUTONS --- */
.btn-icon {
  background: #f0f0f0;
  border: 1px solid #ccc;
  border-radius: 6px;
  padding: 0 1rem;
  cursor: pointer;
  transition: background 0.2s;
}

.btn-icon:hover {
  background: #e4e4e4;
}

.action-buttons {
  display: flex;
  gap: 1rem;
  margin-top: 1rem;
}

.btn-start {
  flex: 1;
  background-color: #007bff;
  color: white;
  border: none;
  padding: 1rem;
  font-size: 1.1rem;
  font-weight: bold;
  border-radius: 8px;
  cursor: pointer;
  box-shadow: 0 4px 6px rgba(0, 123, 255, 0.2);
  transition: background-color 0.2s, transform 0.1s;
}

.btn-start:hover:not(:disabled) {
  background-color: #0056b3;
  transform: translateY(-1px);
}

.btn-start:disabled {
  background-color: #a0c4ff;
  cursor: not-allowed;
  box-shadow: none;
}

.btn-stop {
  flex: 0.3;
  background-color: #dc3545;
  color: white;
  border: none;
  padding: 1rem;
  font-size: 1.1rem;
  font-weight: bold;
  border-radius: 8px;
  cursor: pointer;
  box-shadow: 0 4px 6px rgba(220, 53, 69, 0.2);
  transition: background-color 0.2s, transform 0.1s;
}

.btn-stop:hover {
  background-color: #c82333;
  transform: translateY(-1px);
}

/* --- DASHBOARD GRAPHIQUE --- */
.dashboard {
  margin-top: 2rem;
  padding: 2rem;
  background-color: #f8f9fa;
  border-radius: 12px;
  border: 1px solid #e9ecef;
  text-align: center;
}

.dashboard h3 {
  margin-top: 0;
  color: #343a40;
}

.progress-bar-container {
  width: 100%;
  height: 24px;
  background-color: #e9ecef;
  border-radius: 12px;
  overflow: hidden;
  margin: 1.5rem 0;
  box-shadow: inset 0 1px 3px rgba(0,0,0,0.1);
}

.progress-bar {
  height: 100%;
  background-color: #28a745;
  background-image: linear-gradient(
    45deg, 
    rgba(255,255,255,0.15) 25%, 
    transparent 25%, 
    transparent 50%, 
    rgba(255,255,255,0.15) 50%, 
    rgba(255,255,255,0.15) 75%, 
    transparent 75%, 
    transparent
  );
  background-size: 1rem 1rem;
  transition: width 0.4s ease;
  animation: progress-stripes 1s linear infinite;
}

@keyframes progress-stripes {
  from { background-position: 1rem 0; }
  to { background-position: 0 0; }
}

.stats-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 1.5rem;
}

.stat-card {
  background: white;
  padding: 1.5rem;
  border-radius: 8px;
  box-shadow: 0 2px 6px rgba(0,0,0,0.05);
  display: flex;
  flex-direction: column;
  justify-content: center;
}

.stat-number {
  font-size: 2.5rem;
  font-weight: 800;
  color: #495057;
}

.stat-number.highlight {
  color: #28a745;
}

.stat-label {
  font-size: 0.9rem;
  color: #6c757d;
  text-transform: uppercase;
  letter-spacing: 0.5px;
  margin-top: 0.5rem;
}

/* Animations Vue */
.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.5s ease;
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}
</style>
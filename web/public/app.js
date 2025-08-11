class SystemMonitor {
    constructor() {
        this.ws = null;
        this.cpuChart = null;
        this.cpuHistory = [];
        this.connect();
        this.initCharts();
    }

    connect() {
        const wsUrl = `ws://${window.location.host}`;
        this.ws = new WebSocket(wsUrl);
        
        this.ws.onopen = () => {
            document.getElementById('status').textContent = 'Connected';
        };
        
        this.ws.onmessage = (event) => {
            const data = JSON.parse(event.data);
            this.updateUI(data);
        };
        
        this.ws.onclose = () => {
            document.getElementById('status').textContent = 'Disconnected';
            setTimeout(() => this.connect(), 3000);
        };
    }

    initCharts() {
        const ctx = document.getElementById('cpuChart').getContext('2d');
        this.cpuChart = new Chart(ctx, {
            type: 'line',
            data: {
                labels: [],
                datasets: [{
                    label: 'CPU Usage %',
                    data: [],
                    borderColor: 'rgb(75, 192, 192)',
                    tension: 0.1
                }]
            },
            options: {
                responsive: true,
                scales: {
                    y: {
                        beginAtZero: true,
                        max: 100
                    }
                }
            }
        });
    }

    updateUI(data) {
        // Update OS info
        document.getElementById('os-info').innerHTML = `
            <strong>OS:</strong> ${data.os.name || 'Unknown'}<br>
            <strong>Kernel:</strong> ${data.os.kernel_version || 'Unknown'}<br>
            <strong>Version:</strong> ${data.os.os_version || 'Unknown'}<br>
            <strong>Hostname:</strong> ${data.os.host_name || 'Unknown'}
        `;

        // Update CPU info
        document.getElementById('cpu-info').innerHTML = `
            <strong>Cores:</strong> ${data.cpu.cores}<br>
            <strong>Average Usage:</strong> ${data.cpu.usage_percent.toFixed(1)}%
        `;

        // Update CPU chart
        const now = new Date().toLocaleTimeString();
        this.cpuHistory.push({ time: now, usage: data.cpu.usage_percent });
        if (this.cpuHistory.length > 20) {
            this.cpuHistory.shift();
        }

        this.cpuChart.data.labels = this.cpuHistory.map(h => h.time);
        this.cpuChart.data.datasets[0].data = this.cpuHistory.map(h => h.usage);
        this.cpuChart.update();

        // Update memory info
        const memoryUsedGB = (data.memory.used_bytes / (1024 * 1024 * 1024)).toFixed(2);
        const memoryTotalGB = (data.memory.total_bytes / (1024 * 1024 * 1024)).toFixed(2);
        
        document.getElementById('memory-info').innerHTML = `
            <strong>Used:</strong> ${memoryUsedGB} GB / ${memoryTotalGB} GB (${data.memory.used_percent.toFixed(1)}%)
        `;
        
        document.getElementById('memory-progress').style.width = `${data.memory.used_percent}%`;

        // Update disk table
        const diskTableBody = document.querySelector('#disk-table tbody');
        diskTableBody.innerHTML = '';
        
        data.disks.forEach(disk => {
            const row = diskTableBody.insertRow();
            const totalGB = (disk.total_bytes / (1024 * 1024 * 1024)).toFixed(2);
            const availableGB = (disk.available_bytes / (1024 * 1024 * 1024)).toFixed(2);
            
            row.innerHTML = `
                <td>${disk.name}</td>
                <td>${disk.fs}</td>
                <td>${disk.mount}</td>
                <td>${totalGB} GB</td>
                <td>${availableGB} GB</td>
                <td>${disk.used_percent.toFixed(1)}%</td>
            `;
        });
    }
}

// Initialize the monitor when page loads
document.addEventListener('DOMContentLoaded', () => {
    new SystemMonitor();
});

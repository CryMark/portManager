<template>
  <div class="port-table-container">
    <div class="table-scroll-wrapper">
      <table class="port-table">
        <thead>
          <tr>
            <th width="50px"><input type="checkbox" v-model="selectAll" /></th>
            <th @click="sortBy('port')">端口号</th>
            <th @click="sortBy('protocol')">协议类型</th>
            <th @click="sortBy('process')">进程名</th>
            <th @click="sortBy('pid')">PID</th>
            <th @click="sortBy('state')">状态</th>
          </tr>
        </thead>
        <tbody>
          <tr 
            v-for="port in sortedPorts" 
            :key="port.id"
            @click="$emit('row-click', port)"
            :class="{ 'selected': port.id === selectedId }"
          >
            <td><input type="checkbox" v-model="selectedIds" :value="port.id" /></td>
            <td>{{ port.port }}</td>
            <td>{{ port.protocol }}</td>
            <td>{{ port.process }}</td>
            <td>{{ port.pid }}</td>
            <td :class="'state-' + port.state.toLowerCase()">{{ port.state }}</td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>

<script>
export default {
  props: {
    ports: Array
  },
  data() {
    return {
      selectedIds: [],
      selectedId: null,
      sortKey: 'port',
      sortOrder: 1 // 1=asc, -1=desc
    }
  },
  computed: {
    selectAll: {
      get() {
        return this.ports.length > 0 && 
               this.selectedIds.length === this.ports.length
      },
      set(value) {
        this.selectedIds = value ? this.ports.map(p => p.id) : []
        this.$emit('selection-change', this.selectedPorts)
      }
    },
    selectedPorts() {
      return this.ports.filter(p => this.selectedIds.includes(p.id))
    },
    sortedPorts() {
      return [...this.ports].sort((a, b) => {
        if (a[this.sortKey] > b[this.sortKey]) return this.sortOrder
        if (a[this.sortKey] < b[this.sortKey]) return -1 * this.sortOrder
        return 0
      })
    }
  },
  watch: {
    selectedIds() {
      this.$emit('selection-change', this.selectedPorts)
    }
  },
  methods: {
    sortBy(key) {
      if (this.sortKey === key) {
        this.sortOrder *= -1
      } else {
        this.sortKey = key
        this.sortOrder = 1
      }
    }
  }
}
</script>

<style scoped>
.port-table-container {
  width: 100%;
  overflow: hidden;
  height: 100%;
}

.table-scroll-wrapper {
  width: 100%;
  overflow-x: auto;
  overflow-y: auto;
}

.port-table {
  width: 100%;
  min-width: max-content; /* 使表格宽度根据内容扩展 */
  border-collapse: collapse;
}

/* 固定表头 */
.port-table th {
  position: sticky;
  top: 0;
  background: #f5f5f5;
  z-index: 1;
}

/* 其他原有样式保持不变 */
.port-table th, .port-table td {
  padding: 8px 12px;
  text-align: left;
  border-bottom: 1px solid #eee;
}
.port-table th {
  cursor: pointer;
  user-select: none;
}
.port-table th:hover {
  background: #eaeaea;
}
.port-table tr:hover {
  background: #f9f9f9;
}
.port-table tr.selected {
  background: #e3f2fd;
}

.state-listen { color: #4caf50; }
.state-estab { color: #2196f3; }
.state-close_wait { color: #ff9800; }
</style>
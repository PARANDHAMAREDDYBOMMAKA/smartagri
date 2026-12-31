import { useLayoutEffect, useMemo, useState } from 'react';
import { Image, PanResponder, Platform, Pressable, StyleSheet, View } from 'react-native';
import Animated, { useAnimatedStyle, useSharedValue } from 'react-native-reanimated';

import { CLOSEST, FURTHEST, type Point, TILE, tilesAround, toPixels, toPoint } from '../lib/map';
import { color } from '../lib/theme';
import { MapPin } from './map-pin';
import { Icon, Text } from './ui';

const TILES = 'https://tile.openstreetmap.org';
const START_ZOOM = 16;
const headers = Platform.OS === 'web' ? undefined : { 'User-Agent': 'SmartAgri/1.0' };

export function MapPicker({ center, onMove }: { center: Point; onMove: (point: Point) => void }) {
  const [size, setSize] = useState({ width: 0, height: 0 });
  const [zoom, setZoom] = useState(START_ZOOM);
  const [dragging, setDragging] = useState(false);
  const x = useSharedValue(0);
  const y = useSharedValue(0);

  useLayoutEffect(() => {
    x.set(0);
    y.set(0);
  }, [center, x, y]);

  const pan = useMemo(() => {
    const finish = (dx: number, dy: number) => {
      const middle = toPixels(center, zoom);
      setDragging(false);
      onMove(toPoint({ x: middle.x - dx, y: middle.y - dy }, zoom));
    };
    return PanResponder.create({
      onStartShouldSetPanResponder: () => true,
      onMoveShouldSetPanResponder: () => true,
      onPanResponderTerminationRequest: () => false,
      onPanResponderGrant: () => setDragging(true),
      onPanResponderMove: (_, { dx, dy }) => {
        x.set(dx);
        y.set(dy);
      },
      onPanResponderRelease: (_, { dx, dy }) => finish(dx, dy),
      onPanResponderTerminate: (_, { dx, dy }) => finish(dx, dy),
    });
  }, [center, zoom, onMove, x, y]);

  const layer = useAnimatedStyle(() => ({
    transform: [{ translateX: x.value }, { translateY: y.value }],
  }));
  const tiles = size.width > 0 ? tilesAround(center, zoom, size.width, size.height) : [];

  return (
    <View
      style={styles.map}
      onLayout={({ nativeEvent }) => setSize(nativeEvent.layout)}
      aria-label="Map. Drag to put the pin on your field"
    >
      <View style={StyleSheet.absoluteFill} {...pan.panHandlers}>
        <Animated.View style={[StyleSheet.absoluteFill, layer]}>
          {tiles.map((tile) => (
            <Image
              key={tile.key}
              source={{ uri: `${TILES}/${tile.key}.png`, headers }}
              style={[styles.tile, { left: tile.left, top: tile.top }]}
              fadeDuration={120}
            />
          ))}
        </Animated.View>
      </View>
      <MapPin lifted={dragging} />
      <View style={styles.zoom}>
        <Pressable
          role="button"
          aria-label="Zoom in"
          onPress={() => setZoom(Math.min(zoom + 1, CLOSEST))}
          style={styles.zoomButton}
        >
          <Icon name="plus" />
        </Pressable>
        <View style={styles.zoomLine} />
        <Pressable
          role="button"
          aria-label="Zoom out"
          onPress={() => setZoom(Math.max(zoom - 1, FURTHEST))}
          style={styles.zoomButton}
        >
          <Icon name="minus" />
        </Pressable>
      </View>
      <Text variant="small" style={styles.credit}>
        © OpenStreetMap contributors
      </Text>
    </View>
  );
}

const styles = StyleSheet.create({
  map: { flex: 1, overflow: 'hidden', backgroundColor: '#E6EBE3' },
  tile: { position: 'absolute', width: TILE, height: TILE },
  zoom: {
    position: 'absolute',
    right: 14,
    bottom: 40,
    borderRadius: 12,
    backgroundColor: color.surface,
    boxShadow: '0 1px 4px rgba(0,0,0,0.25)',
  },
  zoomButton: { width: 46, height: 46, alignItems: 'center', justifyContent: 'center' },
  zoomLine: { height: 1, backgroundColor: color.line },
  credit: {
    position: 'absolute',
    left: 0,
    bottom: 24,
    paddingHorizontal: 8,
    fontSize: 12,
    lineHeight: 20,
    color: color.ink,
    backgroundColor: 'rgba(255,255,255,0.8)',
  },
});
